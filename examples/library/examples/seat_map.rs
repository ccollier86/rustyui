//! Open a keyed seat from a painted floor plan and restore its authored focus when details close.
use rustyui_sdl2::{
    canvas::{Input, Interaction},
    Event,
};
rustyui_sdl2::views!();
use views::{seat_details as details, seat_map as floor};

/// Use logical floor coordinates and stable venue record keys to place a curved seating row.
fn seats() -> [floor::SeatsItem<'static>; 4] {
    [
        (17, "A1", 8, 18),
        (8, "A2", 92, 9),
        (32, "A3", 176, 9),
        (3, "A4", 260, 18),
    ]
    .map(|(id, label, x, y)| floor::SeatsItem {
        id,
        label,
        rect: [x, y, 76, 42],
        unavailable: id == 32,
    })
}
/// Drive the existing layer owner and deliver the native button actions to the seating model.
fn main() -> Result<(), String> {
    let seats = seats();
    let base = floor::Props { seats: &seats };
    rustyui_sdl2::with_canvas("Seat map", floor::SIZE, |sdl, p| {
        let mut events = sdl.event_pump()?;
        let mut ui = Interaction::default();
        ui.set_directional_navigation(true);
        let mut selected = None;
        let mut dirty = true;
        loop {
            if dirty {
                let (w, h) = p.canvas.window().size();
                let size = (w.max(1), h.max(1));
                p.canvas
                    .set_logical_size(size.0, size.1)
                    .map_err(|e| e.to_string())?;
                ui.resize(&floor::PAGE, size)?;
                let dialog = selected.map(|label| details::Props { label: Some(label) });
                ui.paint_layers(p, &base, dialog.as_ref())?;
                p.canvas.present();
                dirty = false;
            }
            let event = events.wait_event();
            match event {
                Event::Quit { .. }
                | Event::Window {
                    win_event: sdl2::event::WindowEvent::Close,
                    ..
                } => return Ok(()),
                Event::Window {
                    win_event:
                        sdl2::event::WindowEvent::SizeChanged(..) | sdl2::event::WindowEvent::Exposed,
                    ..
                } => dirty = true,
                _ => {
                    if let Some(input) = rustyui_sdl2::translate(&event) {
                        let (page, owner) = ui.input_layer(&floor::PAGE);
                        dirty = owner.handle_page(page, input);
                        if selected.is_some() {
                            if matches!(input, Input::Escape)
                                || owner
                                    .take_action()
                                    .and_then(|a| a.action(details::action))
                                    .is_some()
                            {
                                selected = None;
                                dirty = true;
                            }
                        } else if let Some(action) = owner.take_action().and_then(floor::action) {
                            selected = match action {
                                floor::Action::Inspect { key } => {
                                    seats.iter().find(|s| s.id == key).map(|s| s.label)
                                }
                                floor::Action::Overview => Some("Main auditorium"),
                            };
                            dirty = true;
                        }
                    }
                }
            }
        }
    })
}
