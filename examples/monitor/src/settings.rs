//! Route the shared studio session between its monitor and native settings page.
use crate::{screen, session::Session, views::settings};
use rustyui_canvas::{Interaction, Page, Painter};
use settings::Model;
use std::time::Instant;

rustyui_sdl2::bind_model!(settings for Session {
    playback_open,
    volume => transport.volume,
});

impl Session {
    /// Select the generated logical canvas and controls for this session's active page.
    pub fn page(&self) -> &'static Page<'static> {
        if self.settings_open {
            &settings::PAGE
        } else {
            &screen::PAGE
        }
    }
    /// Paint the active page using the same underlying transport and file model.
    pub fn draw(&self, state: &mut Interaction, p: &mut impl Painter) -> Result<(), String> {
        if self.settings_open {
            settings::paint_with_props(
                p,
                state,
                &settings::Props {
                    status: Some(self.transport.status()),
                    play_label: Some(self.transport.play_label()),
                    sound_label: Some(self.transport.sound_label()),
                    volume_label: Some(&format!("{}%", self.transport.volume)),
                    ..self.bound_props()
                },
            )
        } else {
            screen::paint_with_props(p, state, &self.props())
        }
    }
    /// Dispatch settings actions after native overlay commands have been applied.
    pub fn settings_action(&mut self, id: usize) -> bool {
        match settings::action(id) {
            Some(settings::Action::Back) => {
                self.settings_open = false;
                self.transport.tick(Instant::now());
            }
            Some(settings::Action::TogglePlay) => self.transport.toggle(Instant::now()),
            Some(settings::Action::ToggleSound) => self.transport.toggle_sound(Instant::now()),
            Some(settings::Action::Restart) => self.transport.restart(Instant::now()),
            None => return false,
        }
        true
    }
}
