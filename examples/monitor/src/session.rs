//! Bind application-owned file information to Signal Desk and handle its typed inspect action.
use crate::screen;
use crate::transport::Transport;
use rustyui_sdl2::{AppEvent, Event};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Default)]
pub(crate) struct Session {
    pub title: Option<String>,
    pub source_label: Option<String>,
    pub(crate) settings_open: bool,
    file: Option<PathBuf>,
    pub(crate) transport: Transport,
}

impl Session {
    /// Request the next frame while the transport is running.
    pub fn deadline(&self) -> Option<Instant> {
        if self.settings_open {
            self.transport.audio_deadline()
        } else {
            self.transport.deadline()
        }
    }
    /// Read current metadata for the selected file and update its displayed type and byte count.
    fn inspect(&mut self) -> bool {
        let Some(file) = &self.file else { return false };
        let kind = file
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("file")
            .to_uppercase();
        let label = match file.metadata() {
            Ok(info) => format!(
                "Source     {kind} · {:.1} MiB",
                info.len() as f64 / 1_048_576.0
            ),
            Err(_) => format!("Source     {kind}"),
        };
        if self.source_label.as_ref() == Some(&label) {
            return false;
        }
        self.source_label = Some(label);
        true
    }

    /// Select a dropped file, or refresh its details when the compiled button emits InspectSession.
    pub fn update(&mut self, event: AppEvent<'_>) -> bool {
        if self.settings_open {
            if let Some(crate::views::settings::Change::Volume(value)) =
                event.change(crate::views::settings::change)
            {
                self.transport.volume = value;
                return true;
            }
        }
        match event {
            AppEvent::Tick(now) => {
                self.transport.tick(now);
                !self.settings_open
            }
            AppEvent::Platform(Event::DropFile { filename, .. }) => {
                let path = PathBuf::from(filename);
                self.title = path.file_stem().map(|s| s.to_string_lossy().into_owned());
                self.file = Some(path);
                self.inspect();
                true
            }
            AppEvent::Button(id) if self.settings_open => self.settings_action(id),
            AppEvent::Button(id) => match screen::action(id) {
                Some(screen::Action::OpenSettings) => {
                    self.settings_open = true;
                    true
                }
                Some(screen::Action::InspectSession) => self.inspect(),
                Some(screen::Action::TogglePlay) => {
                    self.transport.toggle(Instant::now());
                    true
                }
                Some(screen::Action::Restart) => {
                    self.transport.restart(Instant::now());
                    true
                }
                Some(screen::Action::ToggleSound) => {
                    self.transport.toggle_sound(Instant::now());
                    true
                }
                None => false,
            },
            _ => false,
        }
    }

    /// Borrow current values for one frame, preserving the HTML defaults until a file is selected.
    pub fn props(&self) -> screen::Props<'_> {
        let live = &self.transport.meters;
        screen::Props {
            session_title: self.title.as_deref(),
            source_label: self.source_label.as_deref(),
            playhead: Some(&live.playhead),
            loudness: Some(&live.loudness),
            left_db: Some(&live.left),
            right_db: Some(&live.right),
            left_fill: Some(live.levels[0]),
            right_fill: Some(live.levels[1]),
            history: Some(&live.history),
            peak_hold: Some(&live.peak_hold),
            headroom: Some(&live.headroom),
            play_label: Some(self.transport.play_label()),
            sound_label: Some(self.transport.sound_label()),
            status: Some(self.transport.status()),
        }
    }
}

/// Run a complete native Rust app with generated bindings and the reusable SDL2 host.
pub fn run() -> Result<(), String> {
    let model = Session {
        title: std::env::var("SIGNAL_DESK_SESSION_TITLE").ok(),
        ..Session::default()
    };
    rustyui_sdl2::run_app(
        model,
        Session::page,
        Session::deadline,
        Session::update,
        |session, state, painter| session.draw(state, painter),
    )
}
