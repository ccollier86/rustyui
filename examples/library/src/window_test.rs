//! Exercise native window resizing and action dispatch through the SDL event loop.
use crate::{draw, library, update, AppEvent};
use sdl2::{event::Event, mouse::MouseButton};
use std::time::{Duration, Instant};

#[test]
/// Resize a real software SDL window, click the reflowed last card and observe the model on its next paint.
fn resized_window_routes_clicks_to_painted_cards() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    let sdl = sdl2::init()?;
    let events = sdl.event()?;
    let timeout = Instant::now() + Duration::from_secs(5);
    let mut resized = false;
    let mut clicked = false;
    let mut observed = false;
    rustyui_sdl2::run_app(
        "Midnight Transit",
        |_| &library::PAGE,
        |_| Some(timeout),
        |model, event| matches!(event, AppEvent::Tick(_)) || update(model, event),
        |model, state, painter| {
            if Instant::now() >= timeout {
                return Err("window never painted the reflowed selection".into());
            }
            draw(model, state, painter)?;
            if !resized {
                painter
                    .canvas
                    .window_mut()
                    .set_size(375, 800)
                    .map_err(|e| e.to_string())?;
                resized = true;
            } else if !clicked && painter.canvas.logical_size() == (375, 800) {
                let nodes = library::PAGE.button_nodes;
                let [x, y, w, h] = state.bounds(nodes[2])?;
                assert!(y > state.bounds(nodes[1])?[1]);
                let (x, y) = (x + w / 2, y + h / 2);
                let window_id = painter.canvas.window().id();
                events.push_event(Event::MouseButtonDown {
                    timestamp: 0,
                    window_id,
                    which: 0,
                    mouse_btn: MouseButton::Left,
                    clicks: 1,
                    x,
                    y,
                })?;
                events.push_event(Event::MouseButtonUp {
                    timestamp: 0,
                    window_id,
                    which: 0,
                    mouse_btn: MouseButton::Left,
                    clicks: 1,
                    x,
                    y,
                })?;
                clicked = true;
            } else if clicked && *model == "Long Return" {
                observed = true;
                events.push_event(Event::Quit { timestamp: 0 })?;
            }
            Ok(())
        },
    )?;
    assert!(observed);
    Ok(())
}
