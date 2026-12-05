//! Compare control visitation with native pointer hits in a scrollable waitlist and its details dialog.
use rustyui_sdl2::canvas::{Input, Interaction};
rustyui_sdl2::views!();
use views::{seat_details as dialog, seat_waitlist as list};

/// Read just the public row identities, visible logical rectangles and availability reported to a host.
fn visited(ui: &Interaction) -> Vec<(u64, [i32; 4], bool)> {
    let mut rows = Vec::new();
    list::visit_controls(ui, |c| {
        rows.push((c.target.key.unwrap(), c.bounds, c.enabled))
    });
    rows
}

/// Press and release at one logical pixel and return the row action emitted by the native input path.
fn click(ui: &mut Interaction, x: i32, y: i32) -> Option<list::Action> {
    ui.handle_page(&list::PAGE, Input::Down(x, y));
    ui.handle_page(&list::PAGE, Input::Up(x, y));
    ui.take_action().and_then(list::action)
}

#[test]
/// Check partial, hidden and disabled rows as an inner pane scrolls and the base resizes behind a modal.
fn visited_rows_follow_the_native_scrollport() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Seat waitlist", list::SIZE, |_, p| {
        let mut ui = Interaction::default();
        let rows = [
            (14, "Ash"),
            (7, "Birch"),
            (88, "Cedar"),
            (29, "Elm"),
            (102, "Fir"),
            (35, "Oak"),
        ]
        .map(|(id, name)| list::RequestsItem {
            id,
            name,
            listed: id != 88,
            closed: id == 7,
        });
        let base = list::Props { requests: &rows };
        let details = dialog::Props { label: Some("Elm") };
        ui.resize(&list::PAGE, list::SIZE)?;
        ui.paint_layers(p, &base, None::<&dialog::Props>)?;
        // The pane covers y in [30,105). The blank footer is still inside the window.
        assert_eq!(
            visited(&ui),
            [
                (14, [10, 30, 160, 30], true),
                (7, [10, 60, 160, 30], false),
                (29, [10, 90, 160, 15], true)
            ]
        );
        assert_eq!(
            click(&mut ui, 20, 104),
            Some(list::Action::Details { key: 29 })
        );
        assert_eq!(click(&mut ui, 20, 105), None);
        assert_eq!(click(&mut ui, 20, 125), None);
        assert_eq!(click(&mut ui, 20, 65), None);

        ui.handle_page(
            &list::PAGE,
            Input::ScrollAt {
                x: 20,
                y: 75,
                pixels: 45.0,
            },
        );
        assert_eq!(ui.scroll_y(), 0);
        assert_eq!(
            visited(&ui),
            [
                (7, [10, 30, 160, 15], false),
                (29, [10, 45, 160, 30], true),
                (102, [10, 75, 160, 30], true)
            ]
        );
        assert_eq!(click(&mut ui, 20, 29), None);
        assert_eq!(
            click(&mut ui, 20, 45),
            Some(list::Action::Details { key: 29 })
        );

        ui.paint_layers(p, &base, Some(&details))?;
        ui.resize(&list::PAGE, (220, 134))?;
        ui.paint_layers(p, &base, Some(&details))?;
        assert!(visited(&ui).is_empty());
        let (page, owner) = ui.input_layer(&list::PAGE);
        let mut dialog_bounds = None;
        dialog::visit_controls(owner, |c| {
            if c.focused {
                dialog_bounds = Some(c.bounds)
            }
        });
        assert!(dialog_bounds.is_some());
        owner.handle_page(page, Input::Down(11, 53));
        owner.handle_page(page, Input::Up(11, 53));
        assert!(owner.take_action().is_none());

        ui.paint_layers(p, &base, None::<&dialog::Props>)?;
        assert_eq!(
            ui.focused_target().and_then(list::action),
            Some(list::Action::Details { key: 29 })
        );
        assert_eq!(
            visited(&ui),
            [
                (7, [10, 30, 200, 15], false),
                (29, [10, 45, 200, 30], true),
                (102, [10, 75, 200, 14], true)
            ]
        );
        assert_eq!(
            click(&mut ui, 209, 88),
            Some(list::Action::Details { key: 102 })
        );
        assert_eq!(click(&mut ui, 209, 89), None);
        // An ordinary offscreen row is still reachable through keyboard focus reveal.
        assert!(ui.focus_action(&list::PAGE, list::action, list::Action::Details { key: 35 }));
        list::visit_controls(&ui, |c| assert_eq!(c.focused, c.target.key == Some(35)));
        assert_eq!(visited(&ui).last(), Some(&(35, [10, 59, 200, 30], true)));
        Ok(())
    })
}
