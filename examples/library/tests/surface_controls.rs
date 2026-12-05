//! Verify authored keyboard, pointer, semantic and modal behavior on clipped host geometry.
use rustyui_sdl2::canvas::{AccessibleControl, Input, Interaction, LayerView};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::{seat_details as dialog, seat_map as view};

/// Resolve the currently visited native record for a keyed seat, including its projected bounds.
fn seat(ui: &Interaction, key: u64) -> Option<AccessibleControl> {
    let mut found = None;
    view::visit_controls(ui, |c| {
        if c.target.key == Some(key) {
            found = Some(c)
        }
    });
    found
}
#[test]
/// Resize, reorder, move, disable and remove regions while a modal retains exclusive input.
fn projected_seats_share_authored_ownership() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Floor", view::SIZE, |_, p| {
        let mut ui = Interaction::default();
        ui.set_directional_navigation(true);
        ui.resize(&view::PAGE, view::SIZE)?;
        let slot = view::surface_slot(&ui, "floor").unwrap();
        let [x, y, _, _] = slot.bounds;
        let mut rows = [
            view::SeatsItem {
                id: 21,
                label: "A1",
                rect: [-9, 5, 35, 22],
                unavailable: false,
            },
            view::SeatsItem {
                id: 92,
                label: "A2",
                rect: [60, 5, 32, 22],
                unavailable: false,
            },
            view::SeatsItem {
                id: 13,
                label: "A3",
                rect: [108, 5, 32, 22],
                unavailable: true,
            },
            view::SeatsItem {
                id: 14,
                label: "A4",
                rect: [900, 0, 22, 22],
                unavailable: false,
            },
        ];
        let details = dialog::Props { label: Some("A2") };
        ui.paint_layers(p, &view::Props { seats: &rows }, None::<&dialog::Props>)?;
        assert_eq!(seat(&ui, 21).unwrap().bounds, [x, y + 5, 26, 22]);
        assert!(!seat(&ui, 13).unwrap().enabled);
        assert!(seat(&ui, 14).is_none());
        assert_eq!(seat(&ui, 21).unwrap().label_field, Some("seat.label"));
        assert_eq!(
            p.canvas
                .read_pixels(Rect::new(x + 15, y + 24, 1, 1), PixelFormatEnum::RGB24)?,
            [53, 104, 92]
        );
        // A clipped label and its rounded edges must match the same pixels of the full button.
        let sliver = p
            .canvas
            .read_pixels(Rect::new(x, y + 5, 26, 22), PixelFormatEnum::RGB24)?;
        rows[0].rect = [150, 45, 35, 22];
        ui.paint_layers(p, &view::Props { seats: &rows }, None::<&dialog::Props>)?;
        assert_eq!(
            sliver,
            p.canvas
                .read_pixels(Rect::new(x + 159, y + 45, 26, 22), PixelFormatEnum::RGB24)?
        );
        rows[0].rect = [150, 45, 35, 2];
        ui.paint_layers(p, &view::Props { seats: &rows }, None::<&dialog::Props>)?;
        let below = p
            .canvas
            .read_pixels(Rect::new(x + 150, y + 47, 35, 14), PixelFormatEnum::RGB24)?;
        let (pixels, remainder) = below.as_chunks::<3>();
        assert!(remainder.is_empty() && pixels.iter().all(|&rgb| rgb == [32, 49, 58]));
        rows[0].rect = [-9, 5, 35, 22];
        ui.paint_layers(p, &view::Props { seats: &rows }, None::<&dialog::Props>)?;
        ui.handle_page(&view::PAGE, Input::Down(x - 1, y + 12));
        ui.handle_page(&view::PAGE, Input::Up(x - 1, y + 12));
        assert!(ui.take_action().is_none());
        ui.handle_page(&view::PAGE, Input::Down(x + 3, y + 12));
        ui.handle_page(&view::PAGE, Input::Up(x + 3, y + 12));
        assert_eq!(
            ui.take_action().and_then(view::action),
            Some(view::Action::Inspect { key: 21 })
        );
        ui.handle_page(&view::PAGE, Input::Arrow(false));
        assert!(seat(&ui, 92).unwrap().focused);
        ui.handle_page(&view::PAGE, Input::Enter);
        assert_eq!(
            ui.take_action().and_then(view::action),
            Some(view::Action::Inspect { key: 92 })
        );
        ui.paint_layers(p, &view::Props { seats: &rows }, Some(&details))?;
        assert!(seat(&ui, 92).is_none());
        let (page, owner) = ui.input_layer(&view::PAGE);
        assert!(std::ptr::eq(page, &dialog::PAGE));
        owner.handle_page(page, Input::Down(x + 2, y + 12));
        owner.handle_page(page, Input::Up(x + 2, y + 12));
        assert!(owner.take_action().is_none());
        // Prepare the resized shell with its last region keys, then project against the new slot.
        rows.swap(0, 1);
        ui.resize(&view::PAGE, (180, 156))?;
        view::Props { seats: &rows }.prepare(&mut ui)?;
        let resized = view::surface_slot(&ui, "floor").unwrap();
        assert!(resized.bounds[2] < slot.bounds[2] && resized.clip[3] < slot.clip[3]);
        let [left, top, width, _] = resized.bounds;
        let new_box = [left + width - 40, top + 8, 32, 22];
        rows[0].rect = resized.local_rect(new_box);
        ui.paint_layers(p, &view::Props { seats: &rows }, Some(&details))?;
        assert!(seat(&ui, 92).is_none());
        let (_, owner) = ui.input_layer(&view::PAGE);
        assert_eq!(
            owner
                .focused_target()
                .and_then(|a| a.action(dialog::action)),
            Some(dialog::Action::Close)
        );
        ui.paint_layers(p, &view::Props { seats: &rows }, None::<&dialog::Props>)?;
        let restored = seat(&ui, 92).unwrap();
        assert!(restored.focused);
        assert_eq!(restored.bounds, new_box);
        ui.resize(&view::PAGE, view::SIZE)?;
        rows[0].rect = [60, 5, 32, 22];
        ui.paint_layers(p, &view::Props { seats: &rows }, None::<&dialog::Props>)?;
        ui.handle_page(&view::PAGE, Input::Down(x + 63, y + 12));
        rows[0].rect = [66, 6, 40, 22];
        ui.paint_layers(p, &view::Props { seats: &rows }, None::<&dialog::Props>)?;
        ui.handle_page(&view::PAGE, Input::Up(x + 70, y + 12));
        assert!(ui.take_action().is_none());
        ui.paint_layers(p, &view::Props { seats: &rows }, Some(&details))?;
        ui.paint_layers(
            p,
            &view::Props { seats: &rows[1..] },
            None::<&dialog::Props>,
        )?;
        assert_eq!(
            ui.focused_target().and_then(view::action),
            Some(view::Action::Overview)
        );
        ui.handle_page(&view::PAGE, Input::Tab(false));
        assert!(seat(&ui, 21).unwrap().focused);
        ui.resize(&view::PAGE, (100, 120))?;
        ui.paint_layers(p, &view::Props { seats: &rows }, None::<&dialog::Props>)?;
        let clip = view::surface_slot(&ui, "floor").unwrap().clip;
        let r = seat(&ui, 92).unwrap().bounds;
        assert_eq!(r[0] + r[2], clip[0] + clip[2]);
        assert!(ui.focus_action(&view::PAGE, view::action, view::Action::Inspect { key: 21 }));
        ui.handle_page(&view::PAGE, Input::SpaceDown);
        assert!(ui.handle_page(
            &view::PAGE,
            Input::ScrollAt {
                x: clip[0] + 5,
                y: clip[1] + 12,
                pixels: 100.0
            }
        ));
        let moved = view::surface_slot(&ui, "floor").unwrap();
        assert!(moved.bounds[1] < moved.clip[1]);
        assert_eq!(ui.scroll_y(), 0);
        assert!(seat(&ui, 21).is_none());
        assert!(ui.focused_target().is_none());
        for input in [
            Input::SpaceUp,
            Input::Enter,
            Input::Down(clip[0] + 3, clip[1] + 12),
            Input::Up(clip[0] + 3, clip[1] + 12),
        ] {
            ui.handle_page(&view::PAGE, input);
            assert!(ui.take_action().is_none());
        }
        assert!(ui.handle_page(
            &view::PAGE,
            Input::ScrollAt {
                x: clip[0] + 5,
                y: clip[1] + 12,
                pixels: -100.0
            }
        ));
        assert!(ui.focus_action(&view::PAGE, view::action, view::Action::Inspect { key: 21 }));
        ui.paint_layers(p, &view::Props { seats: &rows }, None::<&dialog::Props>)?;
        let clip = view::surface_slot(&ui, "floor").unwrap().clip;
        let [left, top, _, _] = clip;
        assert_eq!(
            p.canvas
                .read_pixels(Rect::new(left + 12, top + 2, 1, 1), PixelFormatEnum::RGB24)?,
            [255, 203, 69]
        );
        assert_eq!(
            p.canvas
                .read_pixels(Rect::new(left - 1, top + 2, 1, 1), PixelFormatEnum::RGB24)?,
            [23, 35, 42]
        );
        Ok(())
    })
}
