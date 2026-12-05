//! Verify content-sized native layout, stable hit targets and keyboard focus across text, data and viewport changes.
use rustyui_sdl2::canvas::{Face, Input, Interaction, MediaPainter, Painter};
rustyui_sdl2::views!();
use views::{article_header as article, device_messages as devices};

/// Find a compiled article element's published rectangle through the same interaction state used for hits.
fn rect(ui: &Interaction, id: &str) -> Result<[i32; 4], String> {
    ui.bounds(
        article::REGIONS
            .iter()
            .find(|(name, _)| *name == id)
            .unwrap()
            .1,
    )
}
/// Dispatch a whole pointer click and decode the article action.
fn click(ui: &mut Interaction, x: i32, y: i32) -> Option<article::Action> {
    ui.handle_page(&article::PAGE, Input::Down(x, y));
    ui.handle_page(&article::PAGE, Input::Up(x, y));
    ui.take_action().and_then(|a| a.action(article::action))
}

/// Measure through the real host while counting font requests during geometry-only preparation.
struct Count<'a, P>(&'a mut P, usize);
impl<P: Painter> Painter for Count<'_, P> {
    /// Count one query before forwarding it to the native font provider.
    fn measure_text(
        &mut self,
        f: Face,
        size: u16,
        text: &str,
        width: rustyui_sdl2::canvas::TextWidth,
        lines: Option<u16>,
    ) -> Result<[f32; 2], String> {
        self.1 += 1;
        self.0.measure_text(f, size, text, width, lines)
    }
    /// A geometry-only preparation must never submit rectangles.
    fn rect(&mut self, _: i32, _: i32, _: u32, _: u32, _: u32) -> Result<(), String> {
        panic!("draw during preparation")
    }
    /// A geometry-only preparation must never draw glyphs.
    fn text(&mut self, _: i32, _: i32, _: Face, _: u16, _: u32, _: &str) -> Result<(), String> {
        panic!("draw during preparation")
    }
}

#[test]
/// Switch between one and two lines, cap the button width, retain keyboard ownership, and cancel a displaced press.
fn article_text_moves_one_shared_hit_box() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Article", article::SIZE, |_, p| {
        let mut ui = Interaction::default();
        ui.resize(&article::PAGE, article::SIZE)?;
        let mut props = article::Props {
            headline: Some("A new report"),
            label: Some("Read"),
        };
        {
            let mut counted = Count(p, 0);
            article::prepare_layout(&mut counted, &mut ui, &props)?;
            let initial = counted.1;
            assert!(initial > 0);
            article::prepare_layout(&mut counted, &mut ui, &props)?;
            assert_eq!(counted.1, initial);
            ui.invalidate_text_layout();
            article::prepare_layout(&mut counted, &mut ui, &props)?;
            assert!(counted.1 > initial);
        }
        let expected_width = p.measure_text(
            Face::Sans,
            16,
            "Read",
            rustyui_sdl2::canvas::TextWidth::MaxContent,
            None,
        )?[0]
            .round() as i32
            + 4;
        assert_eq!(rect(&ui, "headline")?, [8, 8, 284, 16]);
        assert_eq!(rect(&ui, "open")?, [8, 28, expected_width, 24]);
        assert_eq!(click(&mut ui, 8 + expected_width, 36), None);
        assert_eq!(
            click(&mut ui, 8 + expected_width - 1, 36),
            Some(article::Action::Open)
        );
        ui.handle_page(&article::PAGE, Input::Down(20, 30));
        props.headline = Some("A new report on the northern railway and the people who operate it");
        props.label = Some("Read the full article");
        article::paint_with_props(p, &mut ui, &props)?;
        ui.handle_page(&article::PAGE, Input::Up(20, 46));
        assert!(ui.take_action().is_none());
        assert_eq!(rect(&ui, "headline")?[3], 32);
        assert_eq!(rect(&ui, "open")?, [8, 44, 88, 24]);
        assert!(ui.focus_action(&article::PAGE, article::action, article::Action::Open));
        props.headline = Some("The northern railway");
        for (width, lines) in [(124, 2), (300, 1), (132, 2)] {
            ui.resize(&article::PAGE, (width, 150))?;
            ui.paint_layers(p, &props, None::<&article::Props>)?;
            assert_eq!(rect(&ui, "headline")?[3], lines * 16);
            assert_eq!(rect(&ui, "open")?[1], 12 + lines * 16);
            ui.handle_page(&article::PAGE, Input::Enter);
            assert_eq!(
                ui.take_action().and_then(|a| a.action(article::action)),
                Some(article::Action::Open)
            );
        }
        for blank in ["", "   \n\t "] {
            props.headline = Some(blank);
            article::paint_with_props(p, &mut ui, &props)?;
            assert_eq!(rect(&ui, "headline")?[3], 0);
        }
        Ok(())
    })
}
#[test]
/// Reconcile measured text from borrowed keyed rows before hits, including a nested label inside a bounded button.
fn device_messages_remeasure_after_reorder_and_change() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Devices", devices::SIZE, |_, p| {
        let mut ui = Interaction::default();
        ui.resize(&devices::PAGE, devices::SIZE)?;
        let mut rows = [
            devices::MessagesItem {
                id: 4,
                text: "Ready",
                label: "OK",
            },
            devices::MessagesItem {
                id: 9,
                text: "Supply",
                label: "Acknowledge warning",
            },
        ];
        let props = devices::Props { messages: &rows };
        devices::prepare_layout(p, &mut ui, &props)?;
        let read = |ui: &Interaction| {
            let mut seen = Vec::new();
            devices::visit_controls(ui, |c| seen.push((c.target.key.unwrap(), c.bounds)));
            seen
        };
        let before = read(&ui);
        assert_eq!(before[0].1[1], 14);
        assert!(before[0].1[2] > 10 && before[0].1[2] < 50);
        assert_eq!(before[1].1[2], 80);
        let target = devices::Action::Acknowledge { key: 9 };
        assert!(ui.focus_action(&devices::PAGE, devices::action, target));
        rows.swap(0, 1);
        rows[0].text =
            "The supply voltage just fell below the configured minimum on the second input.";
        let props = devices::Props { messages: &rows };
        devices::paint_with_props(
            &mut MediaPainter::new(p, &mut |_, _| Ok(())),
            &mut ui,
            &props,
        )?;
        assert_eq!(read(&ui)[0], (9, [0, 28, 80, 22]));
        ui.handle_page(&devices::PAGE, Input::Enter);
        assert_eq!(ui.take_action().and_then(devices::action), Some(target));
        let diagnostic =
            "A long diagnostic message from the pressure monitor with a second line of detail.";
        let tall: Vec<_> = (1..=10)
            .map(|id| devices::MessagesItem {
                id,
                text: diagnostic,
                label: "OK",
            })
            .collect();
        let props = devices::Props { messages: &tall };
        ui.handle_page(&devices::PAGE, Input::Blur);
        devices::prepare_layout(p, &mut ui, &props)?;
        ui.handle_page(
            &devices::PAGE,
            Input::ScrollAt {
                x: 50,
                y: 20,
                pixels: 280.,
            },
        );
        assert_eq!(ui.scroll_y(), 280);
        ui.resize(&devices::PAGE, (190, 160))?;
        devices::prepare_layout(p, &mut ui, &props)?;
        assert_eq!(ui.scroll_y(), 280);
        Ok(())
    })
}
