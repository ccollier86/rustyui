//! Exercise the compiled monitor with SDL input, application state and real native framebuffer reads.
use crate::{screen, session::Session};
use rustyui_canvas::Interaction;
use rustyui_sdl2::{AppEvent, Event, SdlPainter};
use sdl2::{
    keyboard::{Keycode, Mod},
    mouse::{MouseButton, MouseState},
    pixels::PixelFormatEnum,
    rect::Rect,
};

/// Create a key press matching what the SDL host receives from the platform.
fn key(k: Keycode) -> Event {
    Event::KeyDown {
        timestamp: 0,
        window_id: 1,
        keycode: Some(k),
        scancode: None,
        keymod: Mod::NOMOD,
        repeat: false,
    }
}

/// Make the press and release at a logical point so the test exercises the full click gesture.
fn click(x: i32, y: i32) -> [Event; 2] {
    [
        Event::MouseButtonDown {
            timestamp: 0,
            window_id: 1,
            which: 0,
            mouse_btn: MouseButton::Left,
            clicks: 1,
            x,
            y,
        },
        Event::MouseButtonUp {
            timestamp: 0,
            window_id: 1,
            which: 0,
            mouse_btn: MouseButton::Left,
            clicks: 1,
            x,
            y,
        },
    ]
}

/// Read a small logical pixel region from the SDL renderer.
fn pixels(p: &SdlPainter<'_>, x: i32, y: i32, w: u32, h: u32) -> Vec<u8> {
    p.canvas
        .read_pixels(Rect::new(x, y, w, h), PixelFormatEnum::RGB24)
        .unwrap()
}

#[test]
/// Verify hover, activation, light dismissal, keyboard and replaced model text on one mounted screen.
fn native_events_update_rendered_pixels_and_deliver_actions() {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    std::env::set_var("SDL_AUDIODRIVER", "dummy");
    rustyui_sdl2::with_canvas("test", screen::SIZE, |sdl, p| {
        let mut state = Interaction::default();
        let mut model = Session::default();
        let events = sdl.event()?;
        let mut pump = sdl.event_pump()?;
        let mut actions = Vec::new();
        let mut dispatch = |batch: Vec<Event>, state: &mut Interaction, model: &mut Session| {
            for e in batch {
                events.push_event(e).unwrap();
            }
            for e in pump.poll_iter() {
                if let Some(input) = rustyui_sdl2::translate(&e) {
                    state.handle(&screen::CONTROLS, input);
                    if let Some(i) = state.take_activation() {
                        actions.push(screen::action(i).unwrap());
                        model.update(AppEvent::Button(i));
                    }
                }
            }
        };
        screen::paint_with_props(p, &state, &model.props())?;
        let base_title = pixels(p, 53, 134, 650, 82);
        assert_eq!(pixels(p, 1034, 25, 1, 1), [52, 66, 43]);
        let motion = Event::MouseMotion {
            timestamp: 0,
            window_id: 1,
            which: 0,
            mousestate: MouseState::from_sdl_state(0),
            x: 1050,
            y: 30,
            xrel: 0,
            yrel: 0,
        };
        dispatch(vec![motion], &mut state, &mut model);
        screen::paint_with_props(p, &state, &model.props())?;
        assert_eq!(pixels(p, 1034, 25, 1, 1), [82, 109, 56]);
        dispatch(click(1050, 30).to_vec(), &mut state, &mut model);
        screen::paint_with_props(p, &state, &model.props())?;
        assert_eq!(pixels(p, 910, 226, 1, 1), [225, 230, 214]);
        dispatch(click(910, 220).to_vec(), &mut state, &mut model);
        assert!(state.is_open("session-info"));
        dispatch(click(75, 100).to_vec(), &mut state, &mut model);
        screen::paint_with_props(p, &state, &model.props())?;
        assert_eq!(pixels(p, 910, 226, 1, 1), [37, 40, 36]);
        dispatch(vec![key(Keycode::Tab)], &mut state, &mut model);
        screen::paint_with_props(p, &state, &model.props())?;
        assert_eq!(pixels(p, 1034, 25, 1, 1), [97, 121, 67]);
        dispatch(vec![key(Keycode::Return)], &mut state, &mut model);
        assert!(state.is_open("session-info"));
        dispatch(vec![key(Keycode::Escape)], &mut state, &mut model);
        assert!(!state.is_open("session-info"));
        let file = Event::DropFile {
            timestamp: 0,
            window_id: 1,
            filename: "/album/Silver Tone.flac".into(),
        };
        assert!(model.update(AppEvent::Platform(&file)));
        assert_eq!(model.props().session_title, Some("Silver Tone"));
        assert!(model.props().source_label.unwrap().contains("FLAC"));
        screen::paint_with_props(p, &state, &model.props())?;
        assert_ne!(pixels(p, 53, 134, 650, 82), base_title);
        let clock_and_gutter = pixels(p, 975, 130, 255, 76);
        let long = Event::DropFile {
            timestamp: 0,
            window_id: 1,
            filename: format!("/album/{}.wav", "WIDE e\u{301} Mix — ".repeat(32)),
        };
        model.update(AppEvent::Platform(&long));
        screen::paint_with_props(p, &state, &model.props())?;
        assert_eq!(
            pixels(p, 975, 130, 255, 76),
            clock_and_gutter,
            "the filename must never paint in the clock column"
        );
        let chart = pixels(p, 85, 372, 600, 86);
        let meter = pixels(p, 824, 329, 310, 60);
        let time = std::time::Instant::now() + std::time::Duration::from_millis(870);
        model.update(AppEvent::Tick(time));
        screen::paint_with_props(p, &state, &model.props())?;
        assert_ne!(pixels(p, 85, 372, 600, 86), chart);
        assert_ne!(pixels(p, 824, 329, 310, 60), meter);
        assert_ne!(pixels(p, 975, 130, 255, 76), clock_and_gutter);
        dispatch(click(95, 644).to_vec(), &mut state, &mut model);
        let paused = model.props().playhead.unwrap().to_owned();
        assert_eq!(model.props().status, Some("Paused"));
        model.update(AppEvent::Tick(time + std::time::Duration::from_secs(1)));
        assert_eq!(model.props().playhead, Some(paused.as_str()));
        dispatch(click(245, 647).to_vec(), &mut state, &mut model);
        assert_eq!(model.props().playhead, Some("00:00.00"));
        dispatch(click(95, 644).to_vec(), &mut state, &mut model);
        assert_eq!(model.props().status, Some("Playing"));
        dispatch(click(410, 644).to_vec(), &mut state, &mut model);
        assert_eq!(model.props().sound_label, Some("Mute sound"));
        dispatch(click(410, 644).to_vec(), &mut state, &mut model);
        assert_eq!(model.props().sound_label, Some("Enable sound"));
        assert_eq!(
            actions,
            [
                screen::Action::InspectSession,
                screen::Action::InspectSession,
                screen::Action::TogglePlay,
                screen::Action::Restart,
                screen::Action::TogglePlay,
                screen::Action::ToggleSound,
                screen::Action::ToggleSound
            ]
        );
        Ok(())
    })
    .unwrap();
    automatic_frames().unwrap();
    crate::navigation_test::workflow().unwrap();
}

/// Prove that the host advances the real monitor and draws different pixels without any user input.
fn automatic_frames() -> Result<(), String> {
    use std::time::Duration;
    let sdl = sdl2::init()?;
    let events = sdl.event()?;
    let sender = events.event_sender();
    let closer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(450));
        sender.push_event(Event::Quit { timestamp: 0 })
    });
    let mut times = std::collections::BTreeSet::new();
    let mut meters = std::collections::BTreeSet::new();
    let result = rustyui_sdl2::run_scheduled(
        "frame test",
        screen::SIZE,
        &screen::CONTROLS,
        Session::default(),
        Session::deadline,
        Session::update,
        |session, state, p| {
            let props = session.props();
            screen::paint_with_props(p, state, &props)?;
            times.insert(props.playhead.unwrap().to_owned());
            meters.insert(pixels(p, 824, 329, 310, 1));
            Ok(())
        },
    );
    closer.join().unwrap()?;
    result?;
    assert!(
        times.len() > 2 && meters.len() > 2,
        "running monitor must advance both clock and rendered meter"
    );
    println!(
        "Scheduled native test rendered {} distinct clock values and {} meter widths.",
        times.len(),
        meters.len()
    );
    Ok(())
}
