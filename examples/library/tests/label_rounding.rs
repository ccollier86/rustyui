//! Compare automatically sized bold labels with direct SDL glyph drawing across retained surface and layer updates.
use rustyui_sdl2::{
    canvas::{Face, Interaction, LayerView, MediaPainter, Page, Painter, TextWidth},
    SdlPainter,
};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::{dispatch_board as board, seat_details as dialog};

/// Delegate all retained-host phases, including the painter-aware preparation used before modal focus transfer.
struct Host<'a>(board::Props<'a>);
impl LayerView for Host<'_> {
    /// Identify the retained base page.
    fn page(&self) -> &'static Page<'static> {
        self.0.page()
    }
    /// Reconcile projected rows before text metrics are available.
    fn prepare(&self, ui: &mut Interaction) -> Result<(), String> {
        self.0.prepare(ui)
    }
    /// Reconcile current rows and labels against the same font provider used for paint.
    fn prepare_with_painter(
        &self,
        ui: &mut Interaction,
        p: &mut impl Painter,
    ) -> Result<(), String> {
        self.0.prepare_with_painter(ui, p)
    }
    /// Draw the current borrowed model using the generated layer implementation.
    fn draw(&self, ui: &mut Interaction, p: &mut impl Painter) -> Result<(), String> {
        self.0.draw(ui, p)
    }
}
/// Borrow a projected job slice and show or clear the conditional count and badge.
fn model<'a>(jobs: &'a [board::JobsItem<'a>], count: Option<&'a str>) -> board::Props<'a> {
    board::Props {
        time: Some("1:06 AM"),
        desk: Some("North desk"),
        count,
        show_count: Some(count.is_some()),
        show_badge: Some(count.is_some()),
        jobs,
    }
}
/// Capture the real label pixels then redraw the complete strings independently of the native ellipsis fitter.
fn compare_labels(
    p: &mut SdlPainter<'_>,
    ui: &mut Interaction,
    count: Option<&str>,
    modal: Option<&dialog::Props>,
    phase: &str,
    failures: &mut Vec<String>,
) -> Result<(), String> {
    let mut copies = Vec::new();
    // The clock and count are fixed template nodes preceding the projected jobs.
    for (node, size, value) in [(4, 20, Some("1:06 AM")), (7, 15, count)] {
        let [x, y, w, h] = ui.bounds(node)?;
        let Some(text) = value else {
            assert_eq!((w, h), (0, 0), "hidden count during {phase}");
            continue;
        };
        let advance = p.measure_text(Face::Bold, size, text, TextWidth::MaxContent, None)?[0];
        let expected_width = advance.ceil() as i32;
        let rect = Rect::new(x, y, expected_width as u32, u32::from(size));
        let actual = p.canvas.read_pixels(rect, PixelFormatEnum::RGB24)?;
        if w != expected_width {
            failures.push(format!(
                "{phase}: {text:?} advance {advance}, box {w}, required {expected_width}"
            ));
        }
        copies.push((rect, actual));
        p.rect(x, y, expected_width as u32, u32::from(size), 0x101820)?;
        p.text(x, y, Face::Bold, size, 0xffffff, text)?;
    }
    if let Some(dialog) = modal {
        dialog.draw(ui.input_layer(&board::PAGE).1, p)?;
    }
    for (rect, actual) in copies {
        if actual != p.canvas.read_pixels(rect, PixelFormatEnum::RGB24)? {
            failures.push(format!(
                "{phase}: glyphs differ from drawing the full string at {rect:?}"
            ));
        }
    }
    Ok(())
}

#[test]
/// Exercise exact advances on ordinary, prepared, reprojected and modal frames, including restoring an absent count.
fn projected_rows_keep_full_sized_labels() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Dispatch", board::SIZE, |_, p| {
        let mut ui = Interaction::default();
        ui.resize(&board::PAGE, board::SIZE)?;
        let mut jobs = [
            board::JobsItem {
                id: 51,
                rect: [3, 2, 50, 24],
                label: "Load",
            },
            board::JobsItem {
                id: 83,
                rect: [65, 2, 50, 24],
                label: "Unload",
            },
        ];
        let mut failures = Vec::new();
        board::paint_with_props(p, &mut ui, &model(&jobs, Some("2")))?;
        compare_labels(p, &mut ui, Some("2"), None, "ordinary", &mut failures)?;
        let panel = dialog::Props {
            label: Some("Shift details"),
        };
        let mut previous_count = Some("2");
        for (phase, count, modal) in [
            ("prepare", Some("2"), None),
            ("clear", None, None),
            ("open", Some("2"), Some(&panel)),
            ("retained", Some("2"), Some(&panel)),
            ("close", Some("2"), None),
        ] {
            board::prepare_layout(p, &mut ui, &model(&jobs, previous_count))?;
            let slot = board::surface_slot(&ui, "board").unwrap();
            jobs.swap(0, 1);
            jobs[0].rect = slot.local_rect([slot.bounds[0] + 22, slot.bounds[1] + 4, 50, 24]);
            let mut slots = 0;
            ui.paint_layers(
                &mut MediaPainter::new(p, &mut |_, s| {
                    assert_eq!(s.bounds, slot.bounds);
                    slots += 1;
                    Ok(())
                }),
                &Host(model(&jobs, count)),
                modal,
            )?;
            previous_count = count;
            assert_eq!(slots, 1);
            compare_labels(p, &mut ui, count, modal, phase, &mut failures)?;
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        Ok(())
    })
}
