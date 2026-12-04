//! Verify that the SDL worker channel wakes an idle native window and closes with its host.
use super::{Route, Update};
use std::time::{Duration, Instant};

#[test]
/// Wake a genuinely waiting SDL loop with ordered messages and verify shutdown closes the sender.
fn worker_wakes_idle_window() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    let guard = sdl2::init()?;
    let events = guard.event()?;
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut sender_after = None;
    let mut frames = 0;
    rustyui_sdl2::run_frontend(
        Vec::new(),
        |_| Route::Catalog,
        |_| Some(deadline),
        |_, sender| {
            sender_after = Some(sender.clone());
            let progress = sender.clone();
            sender.run_task("ordered updates", move || {
                std::thread::sleep(Duration::from_millis(25));
                for n in 1..3 {
                    progress.send(n).unwrap();
                }
                3
            })
        },
        |seen, event| match event {
            Update::Message(n) => {
                seen.push(n);
                true
            }
            Update::Input(rustyui_sdl2::AppEvent::Tick(_)) => {
                panic!("typed wake missed its deadline")
            }
            _ => false,
        },
        |seen, _, _| {
            frames += 1;
            if seen.len() == 3 {
                assert_eq!(seen, &[1, 2, 3]);
                events.push_event(sdl2::event::Event::Quit { timestamp: 0 })?;
            }
            Ok(())
        },
    )?;
    assert!(frames >= 2);
    let closed = sender_after.unwrap();
    assert_eq!(closed.send(4), Err(4));
    assert!(closed
        .run_task("closed", || panic!("started work after shutdown"))
        .is_err());
    Ok(())
}
