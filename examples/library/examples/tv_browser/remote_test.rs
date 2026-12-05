//! Drive the TV browser through the real SDL event loop, typed worker inbox and compiled action maps.
use super::{categories, details, guide, initial, Route};
use rustyui_sdl2::{AppEvent, Event, Update};
use sdl2::controller::Button;
use std::time::{Duration, Instant};

#[test]
/// Navigate to Season 4, wait for one query, cross to an episode and restore the same inline playback model.
fn remote_selects_once_and_waits_for_loaded_rows() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    let sdl = sdl2::init()?;
    let events = sdl.event()?;
    let end = Instant::now() + Duration::from_secs(5);
    let mut step = 0;
    let mut replies = 0;
    rustyui_sdl2::run_frontend(
        initial(),
        |m| m.route,
        |_| Some(end),
        |m, s| {
            m.sender = Some(s);
            Ok(())
        },
        |m, event| {
            if matches!(&event, Update::Input(AppEvent::Tick(_))) {
                return true;
            }
            if matches!(&event, Update::Message(_)) {
                replies += 1;
            }
            m.update(event)
        },
        |m, state, p| {
            if Instant::now() >= end {
                return Err(format!("remote scenario timed out at step {step}"));
            }
            m.draw(state, p)?;
            let focus = state.focused_target().and_then(details::action);
            let key = match step {
                0 => {
                    assert_eq!(focus, Some(details::Action::Season { key: 2 }));
                    Button::DPadDown
                }
                1 => {
                    if focus != Some(details::Action::Season { key: 4 }) {
                        return Ok(());
                    }
                    assert_eq!(m.selected, 2);
                    assert_eq!(m.rows[0].id, 20);
                    Button::DPadRight
                }
                2 => {
                    if focus != Some(details::Action::Episode { key: 40 }) {
                        return Ok(());
                    }
                    assert_eq!(m.selected, 4);
                    Button::DPadLeft
                }
                3 => {
                    if focus != Some(details::Action::Season { key: 4 }) {
                        return Ok(());
                    }
                    Button::DPadRight
                }
                4 => {
                    if focus != Some(details::Action::Episode { key: 40 }) {
                        return Ok(());
                    }
                    Button::A
                }
                5 => {
                    if m.route != Route::TvLive {
                        return Ok(());
                    }
                    Button::A
                }
                6 => {
                    if m.route != Route::TvFullscreen {
                        return Ok(());
                    }
                    Button::B
                }
                7..=14 => {
                    use guide::Action::*;
                    let steps = [
                        (Expand, Button::DPadDown),
                        (Weather, Button::DPadRight),
                        (Feature, Button::DPadLeft),
                        (Weather, Button::DPadDown),
                        (Match, Button::DPadUp),
                        (Weather, Button::B),
                        (Toolbar, Button::B),
                        (Categories, Button::A),
                    ];
                    let (expected, input) = steps[step - 7];
                    if m.route != Route::TvLive
                        || state.focused_target().and_then(|a| a.action(guide::action))
                            != Some(expected)
                    {
                        return Ok(());
                    }
                    input
                }
                15 | 16 if m.drawer.open => {
                    let (_, layer) = state.input_layer(&guide::PAGE);
                    let key = if step == 15 { 0 } else { 1 };
                    if layer.focused_target().and_then(categories::action)
                        != Some(categories::Action::Choose { key })
                    {
                        return Ok(());
                    }
                    if step == 15 {
                        Button::DPadDown
                    } else {
                        Button::B
                    }
                }
                17 | 18 if !m.drawer.open && m.route == Route::TvLive => {
                    let target = if step == 17 {
                        guide::Action::Categories
                    } else {
                        guide::Action::Sidebar
                    };
                    if state.focused_target().and_then(|a| a.action(guide::action)) != Some(target)
                    {
                        return Ok(());
                    }
                    Button::B
                }
                _ => {
                    if m.route == Route::TvDetails {
                        events.push_event(Event::Quit { timestamp: 0 })?;
                    }
                    return Ok(());
                }
            };
            events.push_event(Event::ControllerButtonDown {
                timestamp: 0,
                which: 0,
                button: key,
            })?;
            step += 1;
            Ok(())
        },
    )?;
    assert_eq!((step, replies), (19, 1));
    Ok(())
}
