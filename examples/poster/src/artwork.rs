//! Produce one original poster texture in memory for both versions of the demo.
use egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions};

/// Upload a stylized sunset over mountain ridges once and return the host-owned handle.
pub fn load(ctx: &Context) -> TextureHandle {
    const SIDE: usize = 224;
    let mut pixels = Vec::with_capacity(SIDE * SIDE);
    for row in 0..SIDE {
        for col in 0..SIDE {
            let x = col as f32 / SIDE as f32;
            let y = row as f32 / SIDE as f32;
            let sky = Color32::from_rgb(
                (73.0 + 150.0 * y) as u8,
                (65.0 + 69.0 * y) as u8,
                (110.0 + 14.0 * y) as u8,
            );
            let far = 0.68 - 0.31 * (1.0 - ((x - 0.34) * 2.2).abs());
            let near = 0.90 - 0.36 * (1.0 - ((x - 0.77) * 2.4).abs());
            let pixel = if y > near {
                Color32::from_rgb(36, 36, 57)
            } else if y > far {
                Color32::from_rgb(83, 64, 89)
            } else if (x - 0.72).powi(2) + (y - 0.31).powi(2) < 0.105_f32.powi(2) {
                Color32::from_rgb(255, 211, 152)
            } else {
                sky
            };
            pixels.push(pixel);
        }
    }
    ctx.load_texture(
        "ridge-at-dusk",
        ColorImage {
            size: [SIDE, SIDE],
            pixels,
        },
        TextureOptions::LINEAR,
    )
}
