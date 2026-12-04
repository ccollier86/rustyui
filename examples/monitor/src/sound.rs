//! Synthesize the optional audible stereo preview from the same envelopes driving the meters.
use crate::signal::levels;
use sdl2::audio::{AudioQueue, AudioSpecDesired};
const RATE: u32 = 24_000;
pub(crate) struct Sound {
    device: AudioQueue<f32>,
    next_frame: u64,
}

impl Sound {
    /// Open a stereo output device on explicit user activation.
    pub fn open(t: f64) -> Result<Self, String> {
        let device = sdl2::init()?.audio()?.open_queue(
            None,
            &AudioSpecDesired {
                freq: Some(RATE as i32),
                channels: Some(2),
                samples: Some(512),
            },
        )?;
        let mut sound = Self {
            device,
            next_frame: 0,
        };
        sound.seek(t);
        Ok(sound)
    }
    /// Drop queued samples and synchronize the synthesizer to a new transport position.
    pub fn seek(&mut self, t: f64) {
        self.device.pause();
        self.device.clear();
        self.next_frame = (t * f64::from(RATE)) as u64;
    }
    /// Refill a short native audio queue, generating only the samples needed for its next buffer.
    pub fn feed(&mut self, t: f64, gain: f32) -> Result<(), String> {
        let queued = self.device.size() as usize / 8;
        if queued == 0 {
            self.next_frame = (t * f64::from(RATE)) as u64;
        }
        let count = (RATE as usize / 10).saturating_sub(queued);
        let mut samples = Vec::with_capacity(count * 2);
        for block in (0..count).step_by(64) {
            let pos = self.next_frame as f64 / f64::from(RATE);
            let env = levels(pos);
            let bass = [110.0, 130.8128, 164.8138, 98.0][(pos / 2.0) as usize % 4];
            for _ in 0..(count - block).min(64) {
                let phase = std::f64::consts::TAU * self.next_frame as f64 / f64::from(RATE);
                samples.push(gain * 0.20 * env[0] * (bass * phase).sin() as f32);
                samples.push(gain * 0.18 * env[1] * (1.5 * bass * phase).sin() as f32);
                self.next_frame += 1;
            }
        }
        if !samples.is_empty() {
            self.device.queue_audio(&samples)?;
        }
        self.device.resume();
        Ok(())
    }
}
