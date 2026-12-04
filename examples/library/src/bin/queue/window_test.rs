//! Verify a reordered row selects its Rust model through the real SDL host and software painter.
use super::{canvas::Interaction, draw, queue, AppEvent, SetList};
use sdl2::{event::Event, mouse::MouseButton, EventSubsystem};
use std::time::{Duration, Instant};

/// Send a press and release at the center of an actual native control.
fn click(events: &EventSubsystem, window_id: u32, bounds: [i32; 4]) -> Result<(), String> {
    let [left, top, w, h] = bounds;
    let (x, y) = (left + w / 2, top + h / 2);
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
    })
}

/// Find the native rectangle for one generated action using the public canvas interface.
fn bounds(state: &Interaction, action: queue::Action) -> Result<[i32; 4], String> {
    state
        .instances()
        .iter()
        .enumerate()
        .find_map(|(i, n)| {
            (queue::action(state.row_target(n.button?)?) == Some(action)).then(|| state.bounds(i))
        })
        .ok_or_else(|| format!("unmounted action {action:?}"))?
}

#[test]
/// Select a reordered row, shrink the window, wheel to the last row and click its newly visible rectangle.
fn sdl_delivers_row_key_after_reorder() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    let sdl = sdl2::init()?;
    let events = sdl.event()?;
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut step = 0;
    rustyui_sdl2::run_app(
        SetList::demo(),
        |_| &queue::PAGE,
        |_| Some(deadline),
        |set, event| {
            matches!(event, AppEvent::Tick(_))
                || event.action(queue::action).is_some_and(|a| set.apply(a))
        },
        |set, state, painter| {
            if Instant::now() >= deadline {
                return Err(format!("SDL set-list scenario stalled at {step}"));
            }
            draw(set, state, painter)?;
            let id = painter.canvas.window().id();
            match step {
                0 => {
                    click(&events, id, bounds(state, queue::Action::Reverse)?)?;
                    step = 1;
                }
                1 if set.cues[0].id == 3 => {
                    click(
                        &events,
                        id,
                        bounds(state, queue::Action::Select { key: 3 })?,
                    )?;
                    step = 2;
                }
                2 if set.selected == Some(3) => {
                    assert_eq!(set.selected_title(), "Long Return");
                    painter
                        .canvas
                        .window_mut()
                        .set_size(375, 280)
                        .map_err(|e| e.to_string())?;
                    step = 3;
                }
                3 if painter.canvas.logical_size() == (375, 280) => {
                    events.push_event(Event::MouseWheel {
                        timestamp: 0,
                        window_id: id,
                        which: 0,
                        x: 0,
                        y: -40,
                        precise_x: 0.0,
                        precise_y: -40.0,
                        direction: sdl2::mouse::MouseWheelDirection::Normal,
                        mouse_x: 20,
                        mouse_y: 160,
                    })?;
                    step = 4;
                }
                4 if state.scroll_y() > 0 => {
                    let rect = bounds(state, queue::Action::Select { key: 1 })?;
                    assert!(rect[1] >= 0 && rect[1] + rect[3] <= 280);
                    click(&events, id, rect)?;
                    step = 5;
                }
                5 if set.selected == Some(1) => {
                    events.push_event(Event::Quit { timestamp: 0 })?;
                    step = 6;
                }
                _ => (),
            }
            Ok(())
        },
    )?;
    assert_eq!(step, 6);
    Ok(())
}
