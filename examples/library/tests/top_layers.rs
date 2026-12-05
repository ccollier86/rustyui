//! Verify focus-exclusive responsive layers against a changing SDL texture and a reordered native guide.
use rustyui_sdl2::canvas::{Input, Interaction, MediaKind, MediaPainter};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::{layered_channels as guide, tv_categories as drawer};

/// Read one visible pixel from the host renderer.
fn pixel(p: &rustyui_sdl2::SdlPainter<'_>, x: i32, y: i32) -> Result<Vec<u8>, String> {
    p.canvas
        .read_pixels(Rect::new(x, y, 1, 1), PixelFormatEnum::RGB24)
}

#[test]
/// Keep the same texture and scroll offset across open, reorder, dismissal and opener removal.
fn retained_player_and_keyed_return() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Channel guide", guide::SIZE, |_, p| {
        let creator = p.canvas.texture_creator();
        let mut texture = creator
            .create_texture_streaming(PixelFormatEnum::RGB24, 1, 1)
            .map_err(|e| e.to_string())?;
        let mut state = Interaction::default();
        state.resize(&guide::PAGE, guide::SIZE)?;
        let channels = [
            guide::GroupsChannelsItem {
                id: 7,
                name: "Daily news",
                selected: true,
            },
            guide::GroupsChannelsItem {
                id: 8,
                name: "World",
                selected: false,
            },
        ];
        let mut groups = [
            guide::GroupsItem {
                id: 1,
                channels: &channels,
            },
            guide::GroupsItem {
                id: 2,
                channels: &channels,
            },
        ];
        let categories = [
            drawer::CategoriesItem {
                id: 10,
                name: "Unavailable",
                selected: false,
                locked: true,
            },
            drawer::CategoriesItem {
                id: 11,
                name: "All",
                selected: false,
                locked: false,
            },
            drawer::CategoriesItem {
                id: 12,
                name: "Sports",
                selected: true,
                locked: false,
            },
        ];
        let choices = drawer::Props {
            categories: &categories,
        };
        let mut frames = 0u8;
        let mut slots = Vec::new();
        let mut paint = |s: &mut Interaction,
                         groups: &[guide::GroupsItem<'_>],
                         open: bool,
                         host: &mut rustyui_sdl2::SdlPainter<'_>| {
            frames += 1;
            texture
                .update(None, &[frames * 20, 80, 120], 3)
                .map_err(|e| e.to_string())?;
            let mut present =
                |h: &mut rustyui_sdl2::SdlPainter<'_>,
                 slot: rustyui_sdl2::canvas::MediaSlot<'_>| {
                    assert_eq!((slot.source, slot.kind), ("channel", MediaKind::Surface));
                    slots.push((slot.bounds, slot.clip));
                    h.paint_texture(slot, &texture)
                };
            s.paint_layers(
                &mut MediaPainter::new(host, &mut present),
                &guide::Props { groups },
                open.then_some(&choices),
            )?;
            if open {
                assert_eq!(
                    pixel(host, s.bounds(0)?[2] - 5, 10)?,
                    [36, 54, 74],
                    "opaque drawer covers the live frame"
                );
            }
            pixel(host, 8, 8)
        };
        paint(&mut state, &groups, false, p)?;
        state.handle_page(
            &guide::PAGE,
            Input::ScrollAt {
                x: 20,
                y: 100,
                pixels: 50.0,
            },
        );
        assert!(state.focus_row_action(
            &guide::PAGE,
            guide::action,
            guide::Action::Options { key: 8 },
            &[2, 8]
        ));
        let retained_y = state.scroll_y();
        assert!(retained_y > 0 && retained_y < 80);
        paint(&mut state, &groups, false, p)?;
        let first_frame = paint(&mut state, &groups, true, p)?;
        assert!(!state.focus_action(&guide::PAGE, guide::action, guide::Action::Toolbar));
        assert!(!state.handle_page(&guide::PAGE, Input::Scroll(80.0)));
        assert_eq!(state.scroll_y(), retained_y);
        let (page, active) = state.input_layer(&guide::PAGE);
        assert!(std::ptr::eq(page, &drawer::PAGE));
        assert_eq!(
            active.focused_target().and_then(drawer::action),
            Some(drawer::Action::Choose { key: 12 })
        );
        active.handle_page(page, Input::Vertical(true));
        assert_eq!(
            active.focused_target().and_then(drawer::action),
            Some(drawer::Action::Choose { key: 11 })
        );
        active.handle_page(page, Input::Tab(true));
        assert_eq!(
            active.focused_target().and_then(drawer::action),
            Some(drawer::Action::Close)
        );
        active.handle_page(page, Input::Tab(false));
        assert_eq!(
            active.focused_target().and_then(drawer::action),
            Some(drawer::Action::Choose { key: 11 })
        );
        for event in [
            Input::Down(10, 68),
            Input::Up(10, 68),
            Input::ScrollAt {
                x: 5,
                y: 35,
                pixels: 80.0,
            },
        ] {
            active.handle_page(page, event);
            assert!(active.take_action().is_none());
        }
        assert_eq!(
            active.focused_target().and_then(drawer::action),
            Some(drawer::Action::Choose { key: 11 })
        );
        let mut visited = 0;
        guide::visit_controls(&state, |_| visited += 1);
        assert_eq!(visited, 0);
        groups.swap(0, 1);
        let next_frame = paint(&mut state, &groups, true, p)?;
        assert_ne!(
            first_frame, next_frame,
            "video advances underneath the translucent backdrop"
        );
        paint(&mut state, &groups, false, p)?;
        assert_eq!(state.focused_row_path(), Some([2, 8].as_slice()));
        assert_eq!(state.scroll_y(), retained_y);
        paint(&mut state, &groups, true, p)?;
        paint(&mut state, &groups[1..], false, p)?;
        assert_eq!(
            state.focused_row_path(),
            Some([1, 7].as_slice()),
            "selected surviving channel"
        );
        paint(&mut state, &groups[1..], true, p)?;
        paint(&mut state, &[], false, p)?;
        assert_eq!(
            state.focused_target().and_then(guide::action),
            Some(guide::Action::Toolbar)
        );
        assert_eq!(state.scroll_y(), retained_y);
        paint(&mut state, &groups, true, p)?;
        state.resize(&guide::PAGE, (320, 180))?;
        paint(&mut state, &groups, true, p)?;
        let (_, active) = state.input_layer(&guide::PAGE);
        let mut chosen_bounds = None;
        drawer::visit_controls(active, |c| {
            if c.selected == Some(true) {
                chosen_bounds = Some(c.bounds)
            }
        });
        let [x, _, width, _] = chosen_bounds.expect("selected choice remains mounted");
        assert_eq!(
            (x, width),
            (200, 112),
            "40% drawer in a 320px viewport with 8px padding"
        );
        assert_eq!(slots.len(), 11);
        assert!(slots[1..10].iter().all(|s| *s == slots[1]));
        assert_eq!(slots[10].0[2], 320);
        Ok(())
    })
}
