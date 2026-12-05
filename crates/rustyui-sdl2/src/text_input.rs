//! Translate SDL composition and clipboard shortcuts into focused single-line editor operations.
use rustyui_canvas::{Edit, Interaction, Page, TextCommand};
use sdl2::{
    event::Event,
    keyboard::{Keycode, Mod},
    VideoSubsystem,
};

/// Offer an SDL event to the focused text field on the active layer. A true result consumes the event.
/// The callback receives a model proposal only on a committed change. Repaint with the accepted model before the next event.
/// Pass unconsumed events through normal navigation and pointer dispatch on the active input layer.
pub fn handle_editor_event(
    e: &Event,
    page: &Page<'_>,
    state: &mut Interaction,
    video: &VideoSubsystem,
    mut changed: impl FnMut(Edit<'_>),
) -> Result<bool, String> {
    let (page, state) = state.input_layer(page);
    if !state.editing_text(page) {
        return Ok(false);
    }
    let proposal = match e {
        Event::TextEditing { text, .. } => {
            state.compose_text(text);
            return Ok(true);
        }
        Event::TextInput { text, .. } => state.insert_text(text),
        Event::KeyDown {
            keycode: Some(Keycode::Escape),
            ..
        } if state.has_text_composition() => {
            state.compose_text("");
            return Ok(true);
        }
        Event::KeyDown { .. } | Event::KeyUp { .. } if state.has_text_composition() => {
            return Ok(true)
        }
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
        changed(Edit::Text {
            control: source,
            value,
        });
    }
    Ok(true)
}

/// Start SDL text input only while the active layer owns a field in the focused host window.
/// Call after painting or transferring focus. Losing window focus also clears any staged composition.
pub fn sync_editor_session(
    video: &VideoSubsystem,
    page: &Page<'_>,
    ui: &mut Interaction,
    window_focused: bool,
) {
    let (page, owner) = ui.input_layer(page);
    let text = video.text_input();
    if window_focused && owner.editing_text(page) {
        if !text.is_active() {
            text.start();
        }
    } else {
        if text.is_active() {
            text.stop();
        }
        if owner.has_text_composition() {
            owner.compose_text("");
        }
    }
}
