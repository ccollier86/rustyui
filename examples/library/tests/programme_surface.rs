//! Exercise the time projection in a compiled responsive surface under a live preview and a modal.
use rustyui_sdl2::canvas::{lanes::*, Interaction, MediaPainter, MediaSlot, Painter};
use rustyui_sdl2::SdlPainter;
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::{programme_schedule as guide, tv_categories as drawer};

/// Paint each projected role with a distinct colour for framebuffer and pointer checks.
fn color(item: Item) -> u32 {
    match item {
        Item::Tick(_) => 0x223344,
        Item::Marker(_) => 0xffcc66,
        Item::Lane(_) => 0x556677,
        Item::Interval { interval: 2, .. } => 0x885533,
        Item::Interval { .. } => 0x336655,
    }
}
/// Read one rendered logical pixel from SDL's native software target.
fn sample(p: &SdlPainter<'_>, x: i32, y: i32) -> Result<Vec<u8>, String> {
    p.canvas
        .read_pixels(Rect::new(x, y, 1, 1), PixelFormatEnum::RGB24)
}
#[test]
/// Drive uneven cells in a measured host slot and keep projected hits behind the modal input owner.
fn native_pixels_and_hits_share_the_timeline() -> Result<(), String> {
    const M: i64 = 60_000;
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Programme guide", guide::SIZE, |_, p| {
        let rows = (0..2000)
            .map(|id| Lane {
                id,
                intervals: vec![
                    Interval {
                        id: 1,
                        start: -10 * M,
                        end: 30 * M,
                    },
                    Interval {
                        id: 2,
                        start: 30 * M,
                        end: 90 * M,
                    },
                ],
            })
            .collect();
        let data = Lanes::new(rows)?;
        let mut time = State::new(0..120 * M, 60 * M)?;
        let mut frame = Frame::default();
        let mut ui = Interaction::default();
        ui.resize(&guide::PAGE, guide::SIZE)?;
        let choices = [drawer::CategoriesItem {
            id: 2,
            name: "Sports",
            locked: false,
            selected: true,
        }];
        let mut preview_slots = Vec::new();
        let mut previous = None;
        for stage in 0..4 {
            if stage == 3 {
                ui.resize(&guide::PAGE, (600, 360))?
            }
            let open = stage == 2;
            let mut viewport = None;
            let mut present = |h: &mut SdlPainter<'_>, slot: MediaSlot<'_>| {
                if slot.source == "preview" {
                    preview_slots.push((slot.bounds, slot.clip));
                    return Ok(());
                }
                assert_eq!(slot.source, "schedule");
                let v = Viewport::from_slot(
                    slot,
                    Metrics {
                        label_width: 100,
                        ruler_height: 25,
                        row_height: 35,
                    },
                )?;
                viewport = Some(v);
                frame.project(
                    &data,
                    &time,
                    v,
                    Decorations {
                        ticks: Some(Ticks {
                            origin: 0,
                            step: 1_800_000u64.try_into().unwrap(),
                        }),
                        markers: &[Marker {
                            id: 0,
                            position: 30 * M,
                            width: 1,
                            input: MarkerInput::PassThrough,
                        }],
                    },
                );
                assert!(
                    frame.regions().len() < 50,
                    "only visible lanes and intervals"
                );
                for part in frame.regions() {
                    let [x, y, w, b] = part.rect;
                    h.rect(x, y, w as u32, b as u32, color(part.item))?;
                }
                Ok(())
            };
            ui.paint_layers(
                &mut MediaPainter::new(p, &mut present),
                &guide::Props::default(),
                open.then_some(&drawer::Props {
                    categories: &choices,
                }),
            )?;
            let v = viewport.unwrap();
            let rect = |item| {
                frame
                    .regions()
                    .iter()
                    .find(|r| r.item == item)
                    .unwrap()
                    .rect
            };
            let marker = rect(Item::Marker(0));
            let tick = rect(Item::Tick(30 * M));
            assert_eq!(marker[0], tick[0]);
            let lane = if stage == 0 { 0 } else { 1 };
            let label = rect(Item::Lane(lane));
            let y = label[1] + 2;
            assert_eq!(frame.hit(label[0] + 3, y), Some(Hit::Lane(lane)));
            assert_eq!(
                frame.hit(marker[0] - 1, y).unwrap().item(),
                Item::Interval { lane, interval: 1 }
            );
            assert!(matches!(
                frame.hit(marker[0], y),
                Some(Hit::Interval { interval: 2, .. })
            ));
            if open {
                let (page, owner) = ui.input_layer(&guide::PAGE);
                assert!(std::ptr::eq(page, &drawer::PAGE));
                owner.handle_page(page, rustyui_sdl2::canvas::Input::Down(label[0] + 2, y));
                owner.handle_page(page, rustyui_sdl2::canvas::Input::Up(label[0] + 2, y));
                assert!(owner.take_action().is_none());
            } else {
                assert_eq!(sample(p, marker[0], y)?, [255, 204, 102]);
                assert_eq!(sample(p, marker[0] - 1, y)?, [51, 102, 85]);
                assert_eq!(sample(p, marker[0] + 1, y)?, [136, 85, 51]);
                assert_eq!(sample(p, label[0] + 3, y)?, [85, 102, 119]);
            }
            if stage == 0 {
                previous = Some((marker, label, tick));
                time.pan_pixels(&data, v, 20, 35);
            } else if stage == 1 {
                let (old, old_label, old_tick) = previous.unwrap();
                assert!((old[0] - marker[0] - 20).abs() <= 1);
                assert_eq!(label, old_label);
                assert_eq!(tick[1], old_tick[1]);
            }
        }
        assert_eq!(preview_slots.len(), 4);
        assert!(preview_slots[1..3].iter().all(|v| v == &preview_slots[0]));
        Ok(())
    })
}
