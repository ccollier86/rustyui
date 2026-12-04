//! Translate native SDL window, pointer and keyboard events into logical screen input.
use rustyui_canvas::Input;
use sdl2::{
    event::{Event, WindowEvent},
    keyboard::{Keycode, Mod},
    mouse::{MouseButton, MouseWheelDirection},
};

/// Ignore repeated key-down events and preserve SDL's logical mouse coordinates after resizing.
pub fn translate(event: &Event) -> Option<Input> {
    Some(match *event {
        Event::MouseMotion { x, y, .. } => Input::Move(x, y),
        Event::MouseButtonDown {
            mouse_btn: MouseButton::Left,
            x,
            y,
            ..
        } => Input::Down(x, y),
        Event::MouseButtonUp {
            mouse_btn: MouseButton::Left,
            x,
            y,
            ..
        } => Input::Up(x, y),
        Event::MouseWheel {
            x,
            y,
            precise_x,
            precise_y,
            mouse_x,
            mouse_y,
            direction,
            ..
        } => {
            let ticks = if precise_y != 0.0 {
                precise_y
            } else {
                y as f32
            };
            let sign = if direction == MouseWheelDirection::Flipped {
                1.0
            } else {
                -1.0
            };
            let horizontal = if precise_x != 0.0 {
                precise_x
            } else {
                x as f32
            };
            if horizontal != 0.0 {
                return Some(Input::PanAt {
                    x: mouse_x,
                    y: mouse_y,
                    dx: sign * horizontal * 40.0,
                    dy: sign * ticks * 40.0,
                });
            }
            Input::ScrollAt {
                x: mouse_x,
                y: mouse_y,
                pixels: sign * ticks * 40.0,
            }
        }
        Event::ControllerButtonDown { button, .. } => match button {
            sdl2::controller::Button::DPadLeft => Input::Arrow(true),
            sdl2::controller::Button::DPadRight => Input::Arrow(false),
            sdl2::controller::Button::DPadUp => Input::Vertical(true),
            sdl2::controller::Button::DPadDown => Input::Vertical(false),
            sdl2::controller::Button::A => Input::Enter,
            sdl2::controller::Button::Back | sdl2::controller::Button::B => Input::Escape,
            _ => return None,
        },
        Event::KeyDown {
            keycode: Some(Keycode::PageUp),
            ..
        } => Input::PageUp,
        Event::KeyDown {
            keycode: Some(Keycode::PageDown),
            ..
        } => Input::PageDown,
        Event::KeyDown {
            keycode: Some(k),
            keymod,
            repeat: false,
            ..
        } => match k {
            Keycode::Left => Input::Arrow(true),
            Keycode::Right => Input::Arrow(false),
            Keycode::Up => Input::Vertical(true),
            Keycode::Down => Input::Vertical(false),
            Keycode::Home => Input::TabEdge(false),
            Keycode::End => Input::TabEdge(true),
            Keycode::Escape | Keycode::AcBack => Input::Escape,
            Keycode::Tab => Input::Tab(keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD)),
            Keycode::Return | Keycode::KpEnter => Input::Enter,
            Keycode::Space => Input::SpaceDown,
            _ => return None,
        },
        Event::KeyUp {
            keycode: Some(Keycode::Space),
            ..
        } => Input::SpaceUp,
        Event::Window {
            win_event: WindowEvent::Leave,
            ..
        } => Input::Leave,
        Event::Window {
            win_event: WindowEvent::FocusLost,
            ..
        } => Input::Blur,
        _ => return None,
    })
}
