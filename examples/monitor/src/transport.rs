//! Own the preview clock, scheduled frame deadlines and optional audio output.
use crate::{signal::Telemetry, sound::Sound};
use std::time::{Duration, Instant};

pub(crate) struct Transport {
    start: Option<Instant>,
    elapsed: Duration,
    next: Instant,
    sound: Option<Sound>,
    audio_failed: bool,
    pub meters: Telemetry,
    pub volume: i32,
}
impl Default for Transport {
    /// Start the visual simulation immediately with the sound off.
    fn default() -> Self {
        let now = Instant::now();
        let mut result = Self {
            start: Some(now),
            elapsed: Duration::ZERO,
            next: now,
            sound: None,
            audio_failed: false,
            meters: Telemetry::default(),
            volume: 50,
        };
        result.tick(now);
        result
    }
}
impl Transport {
    /// Return the current playhead position, preserving paused time.
    pub fn position(&self, now: Instant) -> Duration {
        self.elapsed
            + self
                .start
                .map_or(Duration::ZERO, |s| now.saturating_duration_since(s))
    }
    /// Provide the next redraw deadline while the transport runs.
    pub fn deadline(&self) -> Option<Instant> {
        self.start.map(|_| self.next)
    }
    /// Wake an offscreen transport only when it has an active audio queue to feed.
    pub fn audio_deadline(&self) -> Option<Instant> {
        self.sound.as_ref().and_then(|_| self.deadline())
    }
    /// Return the action offered by the transport button.
    pub fn play_label(&self) -> &'static str {
        if self.start.is_some() {
            "Pause"
        } else {
            "Play"
        }
    }
    /// Return the current transport status for the footer.
    pub fn status(&self) -> &'static str {
        if self.start.is_some() {
            "Playing"
        } else {
            "Paused"
        }
    }
    /// Return the available sound action, including retry if the device is unavailable.
    pub fn sound_label(&self) -> &'static str {
        if self.sound.is_some() {
            "Mute sound"
        } else if self.audio_failed {
            "Retry sound"
        } else {
            "Enable sound"
        }
    }

    /// Update sampled levels at the current playhead position and schedule the next visual frame.
    pub fn tick(&mut self, now: Instant) {
        let t = self.position(now).as_secs_f64();
        self.meters.sample(t);
        if let Some(sound) = &mut self.sound {
            if self.start.is_some() && sound.feed(t, self.volume as f32 / 100.0).is_err() {
                self.sound = None;
                self.audio_failed = true;
            }
        }
        self.next = now + Duration::from_nanos(16_666_667);
    }
    /// Pause or resume both the displayed clock and any active audio at the same position.
    pub fn toggle(&mut self, now: Instant) {
        self.elapsed = self.position(now);
        self.start = if self.start.is_some() {
            None
        } else {
            Some(now)
        };
        if let Some(s) = &mut self.sound {
            s.seek(self.elapsed.as_secs_f64());
        }
        self.tick(now);
    }
    /// Seek to the start, preserving the chosen play or pause state.
    pub fn restart(&mut self, now: Instant) {
        self.elapsed = Duration::ZERO;
        self.start = self.start.map(|_| now);
        if let Some(s) = &mut self.sound {
            s.seek(0.0);
        }
        self.tick(now);
    }
    /// Toggle the audio output, leaving the visual simulation available without an audio device.
    pub fn toggle_sound(&mut self, now: Instant) {
        if self.sound.take().is_none() {
            self.sound = Sound::open(self.position(now).as_secs_f64()).ok();
            self.audio_failed = self.sound.is_none();
        }
        self.tick(now);
    }
}
