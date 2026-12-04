//! Translate SDL composition and clipboard shortcuts into focused single-line editor operations.
use rustyui_canvas::{Interaction, TextCommand};
use sdl2::{
    event::Event,
    keyboard::{Keycode, Mod},
    VideoSubsystem,
};

/// Consume text-specific events and deliver committed model changes before the next frame.
pub(super) fn handle(
    e: &Event,
    state: &mut Interaction,
    video: &VideoSubsystem,
    mut changed: impl FnMut(usize, &str),
) -> Result<bool, String> {
    let proposal = match e {
        Event::TextEditing { text, .. } => {
            state.compose_text(text);
            return Ok(true);
        }
        Event::TextInput { text, .. } => state.insert_text(text),
        Event::KeyUp {
            keycode: Some(Keycode::Space),
            ..
        } => return Ok(true),
        Event::KeyDown {
            keycode: Some(key),
            keymod,
            ..
        } => {
            let extend = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
            let shortcut =
                keymod.intersects(Mod::LGUIMOD | Mod::RGUIMOD | Mod::LCTRLMOD | Mod::RCTRLMOD);
            match *key {
                Keycode::A if shortcut => state.edit_text(TextCommand::SelectAll),
                Keycode::C | Keycode::X if shortcut => {
                    let text = state.selected_text();
                    if text.is_empty() {
                        return Ok(true);
                    }
                    video.clipboard().set_clipboard_text(text)?;
                    if *key == Keycode::X {
                        state.insert_text("")
                    } else {
                        None
                    }
                }
                Keycode::V if shortcut => state.insert_text(&video.clipboard().clipboard_text()?),
                Keycode::Left | Keycode::Right => state.edit_text(TextCommand::Move {
                    left: *key == Keycode::Left,
                    extend,
                }),
                Keycode::Home | Keycode::End => state.edit_text(TextCommand::Edge {
                    end: *key == Keycode::End,
                    extend,
                }),
                Keycode::Backspace | Keycode::Delete => state.edit_text(TextCommand::Delete {
                    backward: *key == Keycode::Backspace,
                }),
                Keycode::Space => return Ok(true),
                _ => return Ok(false),
            }
        }
        _ => return Ok(false),
    };
    if let Some((source, value)) = proposal {
        changed(source, value);
    }
    Ok(true)
}
