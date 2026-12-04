//! Drive a complete native settings workflow through the SDL host and the real session model.
use crate::{
    session::Session,
    views::{midnight, settings},
};
use rustyui_canvas::{Interaction, Tab};
use rustyui_sdl2::{AppEvent, Event, SdlPainter};
use sdl2::{
    keyboard::{Keycode, Mod},
    mouse::MouseButton,
    pixels::PixelFormatEnum,
    rect::Rect,
};
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

/// Queue a complete pointer click in the host's logical coordinates.
fn click(events: &sdl2::EventSubsystem, x: i32, y: i32) -> Result<(), String> {
    for down in [true, false] {
        let button = if down {
            Event::MouseButtonDown {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mouse_btn: MouseButton::Left,
                clicks: 1,
                x,
                y,
            }
        } else {
            Event::MouseButtonUp {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mouse_btn: MouseButton::Left,
                clicks: 1,
                x,
                y,
            }
        };
        events.push_event(button)?;
    }
    Ok(())
}
/// Queue a keyboard navigation event.
fn key(events: &sdl2::EventSubsystem, k: Keycode) -> Result<(), String> {
    events.push_event(Event::KeyDown {
        timestamp: 0,
        window_id: 1,
        keycode: Some(k),
        scancode: None,
        keymod: Mod::NOMOD,
        repeat: false,
    })
}
/// Record the model and visible layers delivered to the native painter on each frame.
#[derive(Default)]
struct Frames {
    settings: bool,
    drawer: bool,
    paused: bool,
    tabs: bool,
    stereo: bool,
    modal: bool,
    back: bool,
}
impl Frames {
    /// Inspect the page actually rendered by the host and sample modal/background pixels.
    fn observe(
        &mut self,
        app: &Session,
        state: &Interaction,
        p: &SdlPainter<'_>,
    ) -> Result<(), String> {
        let page = app.page();
        if std::ptr::eq(page, &settings::PAGE) {
            self.settings = true;
            assert!(
                app.deadline().is_none(),
                "silent settings should sleep between input events"
            );
            assert_eq!(p.canvas.window().title(), settings::PAGE.title);
            assert_eq!(state.is_open("preferences"), app.playback_open);
            self.drawer |= app.playback_open;
            self.paused |= self.drawer && app.props().status == Some("Paused");
            self.tabs |= state.is_open("reference");
            self.stereo |= state.is_open("reference")
                && state.tab_selected(Tab {
                    group: "meter-tabs",
                    panel: "stereo-panel",
                    initial: false,
                });
            if state.is_open("restart-confirm") {
                self.modal = true;
                let rgb = p
                    .canvas
                    .read_pixels(Rect::new(5, 5, 1, 1), PixelFormatEnum::RGB24)?;
                assert!(rgb[0] < 18, "modal backdrop should dim the page");
            }
        } else if self.settings {
            assert!(std::ptr::eq(page, &midnight::PAGE));
            assert_eq!(app.props().status, Some("Paused"));
            assert_eq!(app.props().playhead, Some("00:00.00"));
            assert_eq!(app.transport.volume, 99);
            assert!(!state.is_open("reference"));
            self.back = true;
        }
        Ok(())
    }
}

/// Check navigation, blocking, focus restoration, tab switching and confirmed model changes in one window.
pub(crate) fn workflow() -> Result<(), String> {
    let sdl = sdl2::init()?;
    let events = sdl.event()?;
    click(&events, 917, 45)?; // settings
    click(&events, 120, 400)?; // drawer
    click(&events, 980, 177)?; // pause in drawer
    click(&events, 1010, 426)?;
    key(&events, Keycode::End)?;
    key(&events, Keycode::Left)?;
    click(&events, 740, 395)?; // covered reference trigger must be inert
    key(&events, Keycode::Escape)?;
    click(&events, 735, 398)?; // reference
    click(&events, 860, 350)?; // stereo tab
    key(&events, Keycode::Left)?;
    key(&events, Keycode::End)?;
    key(&events, Keycode::Escape)?;
    click(&events, 1050, 551)?; // confirmation
    key(&events, Keycode::Escape)?; // cancel
    click(&events, 1050, 551)?;
    click(&events, 720, 415)?; // confirm
    click(&events, 1100, 42)?; // back
    events.push_event(Event::Quit { timestamp: 0 })?;
    let mut app = Session::default();
    app.update(AppEvent::Tick(Instant::now() + Duration::from_secs(3)));
    let frames = RefCell::new(Frames::default());
    rustyui_sdl2::run_app(
        app,
        Session::page,
        |_| None,
        Session::update,
        |m, s, p| {
            m.draw(s, p)?;
            frames.borrow_mut().observe(m, s, p)
        },
    )?;
    let f = frames.into_inner();
    assert!(f.settings && f.drawer && f.paused && f.tabs && f.stereo && f.modal && f.back);
    Ok(())
}
