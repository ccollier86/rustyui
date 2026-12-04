//! Handwritten native reference for the stereo output section, in local coordinates.
use rustyui_canvas::{Face, Painter};

pub const SIZE: (u32, u32) = (456, 310);

/// Paint the two stereo lanes and their peak and headroom readouts.
pub fn paint(p: &mut impl Painter) -> Result<(), String> {
    p.rect(0, 0, 456, 310, 0x252824)?;
    p.text(28, 25, Face::Bold, 30, 0xeff0e8, "Stereo output")?;
    p.text(28, 68, Face::Mono, 13, 0xafb4a6, "PEAK LEVEL  /  dBFS")?;
    for (channel, y, length, value) in [("L", 105, 254, "−3.2"), ("R", 146, 232, "−4.8")] {
        p.text(28, y + 1, Face::Bold, 17, 0xf1f2e7, channel)?;
        p.rect(56, y, 310, 18, 0x42473e)?;
        p.rect(56, y, length, 18, 0xcafa7a)?;
        p.text(386, y - 1, Face::Mono, 15, 0xdbdfd1, value)?;
    }
    p.rect(28, 205, 400, 1, 0x50554b)?;
    p.text(28, 226, Face::Mono, 13, 0xafb4a6, "TRUE PEAK")?;
    p.text(235, 226, Face::Mono, 13, 0xafb4a6, "HEADROOM")?;
    p.text(28, 252, Face::Sans, 25, 0xf1f2e7, "−1.1 dBTP")?;
    p.text(235, 252, Face::Sans, 25, 0xf1f2e7, "1.1 dB")?;
    Ok(())
}
