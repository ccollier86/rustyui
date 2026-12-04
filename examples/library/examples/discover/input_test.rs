//! Exercise searching, submitting a match, and seeking through the native SDL host loop.
use super::{model::Catalog, view};
use rustyui_sdl2::{AppEvent, Event};
use sdl2::keyboard::{Keycode, Mod};
use std::time::{Duration, Instant};

#[test]
/// Paste a real clipboard value, submit a filtered title, then edit its playhead from the keyboard.
fn search_select_and_seek_update_the_application() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    let sdl = sdl2::init()?;
    let events = sdl.event()?;
    let video = sdl.video()?;
    video.clipboard().set_clipboard_text("South")?;
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut step = 0;
    let push = |keycode, keymod| {
        events.push_event(Event::KeyDown {
            timestamp: 0,
            window_id: 0,
            keycode: Some(keycode),
            scancode: None,
            keymod,
            repeat: false,
        })
    };
    rustyui_sdl2::run_app(
        Catalog::new(),
        |_| &view::PAGE,
        |_| Some(deadline),
        |m, event| matches!(event, AppEvent::Tick(_)) || m.update(event),
        |m, state, p| {
            if Instant::now() >= deadline {
                return Err(format!("catalog input timed out at {step}"));
            }
            let props = m.props();
            view::paint_with_props(p, state, &props)?;
            match step {
                0 => push(Keycode::Tab, Mod::NOMOD)?,
                1 if state.editing_text(&view::PAGE) => push(Keycode::V, Mod::LCTRLMOD)?,
                2 if props.query == Some("South") => push(Keycode::Return, Mod::NOMOD)?,
                3 if props.position == Some(60) => push(Keycode::Tab, Mod::NOMOD)?,
                4 if !state.editing_text(&view::PAGE) => push(Keycode::Right, Mod::NOMOD)?,
                5 if props.position == Some(65) => {
                    events.push_event(Event::Quit { timestamp: 0 })?
                }
                _ => return Ok(()),
            }
            step += 1;
            Ok(())
        },
    )?;
    assert_eq!(step, 6);
    Ok(())
}
