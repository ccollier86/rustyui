//! Generate smoothly varying, repeatable stereo test levels and a live meter history.
const FLOOR_DB: f32 = -48.0;

/// Hash one time bucket into a stable unit value, without global state or a random-number dependency.
fn noise(bucket: i64, seed: u32) -> f32 {
    let mut x = (bucket as u32).wrapping_add(seed).wrapping_mul(0x9e37_79b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85eb_ca6b);
    (x ^ (x >> 13)) as f32 / u32::MAX as f32
}

/// Interpolate between adjacent pseudo-random targets with continuous velocity at the join.
fn drift(t: f64, seed: u32) -> f32 {
    let i = t.floor() as i64;
    let x = (t - t.floor()) as f32;
    let blend = x * x * (3.0 - 2.0 * x);
    noise(i, seed) * (1.0 - blend) + noise(i + 1, seed) * blend
}

/// Generate stereo amplitude envelopes with a beat and independent left and right variation.
pub(crate) fn levels(t: f64) -> [f32; 2] {
    let beat = (t * 2.0).rem_euclid(1.0) as f32;
    let pulse = (1.0 - beat).powi(3);
    [
        0.14 + 0.41 * drift(t * 1.7, 17) + 0.36 * pulse,
        0.11 + 0.47 * drift(t * 1.43, 71) + 0.31 * (1.0 - (beat + 0.16).fract()).powi(3),
    ]
}

/// Return the sample-envelope level in decibels relative to full scale.
fn db(level: f32) -> f32 {
    20.0 * level.max(0.00001).log10()
}

/// Format elapsed time as minutes, seconds and hundredths for the clock.
fn clock(seconds: f64) -> String {
    let ticks = (seconds * 100.0) as u64;
    format!(
        "{:02}:{:02}.{:02}",
        ticks / 6000,
        (ticks / 100) % 60,
        ticks % 100
    )
}

#[derive(Default)]
pub(crate) struct Telemetry {
    pub playhead: String,
    pub loudness: String,
    pub left: String,
    pub right: String,
    pub levels: [f32; 2],
    pub peak_hold: String,
    pub headroom: String,
    pub history: Vec<f32>,
}

impl Telemetry {
    /// Sample the demo signal at the transport position and derive the displayed preview measurements.
    pub fn sample(&mut self, t: f64) {
        let amplitudes = levels(t);
        let peaks = amplitudes.map(db);
        self.playhead = clock(t);
        self.left = format!("{:.1}", peaks[0]);
        self.right = format!("{:.1}", peaks[1]);
        self.levels = peaks.map(|v| ((v - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0));
        self.history.resize(60, 0.0);
        let mut power = 0.0;
        let mut held = 0.0_f32;
        for (i, bar) in self.history.iter_mut().enumerate() {
            let pair = levels(t - (59 - i) as f64 * 0.2);
            *bar = pair[0].max(pair[1]);
            power += 0.25 * (pair[0] * pair[0] + pair[1] * pair[1]);
            if i >= 55 {
                held = held.max(*bar);
            }
        }
        // A simulated loudness readout for the UI preview; the synth is not a calibrated LUFS meter.
        self.loudness = format!("{:.1}", 10.0 * (power / 60.0).log10() - 3.3);
        self.peak_hold = format!("{:.1} dBFS", db(held));
        self.headroom = format!("{:.1} dB", -db(amplitudes[0].max(amplitudes[1])));
    }
}
