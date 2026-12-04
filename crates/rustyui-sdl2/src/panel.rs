//! Rasterize rounded card backgrounds with straight-alpha blending and no intermediate texture.
use sdl2::{
    pixels::Color,
    rect::Rect,
    render::{BlendMode, WindowCanvas},
};

/// Draw each covered pixel once, restoring the caller's draw color and blend mode on every return path.
pub(super) fn fill(
    canvas: &mut WindowCanvas,
    [x, y, w, h]: [i32; 4],
    radius: u16,
    rgba: u32,
) -> Result<(), String> {
    if w <= 0 || h <= 0 {
        return Ok(());
    }
    let old_color = canvas.draw_color();
    let old_blend = canvas.blend_mode();
    let [red, green, blue, alpha] = rgba.to_be_bytes();
    canvas.set_draw_color(Color::RGBA(red, green, blue, alpha));
    canvas.set_blend_mode(BlendMode::Blend);
    let r = i32::from(radius).min(w / 2).min(h / 2);
    let result = (|| {
        for i in 0..r {
            let d = (r - i) as f64 - 0.5;
            let inset = (f64::from(r) - (f64::from(r).powi(2) - d * d).sqrt()).round() as i32;
            let span = (w - 2 * inset) as u32;
            if span > 0 {
                canvas.fill_rect(Rect::new(x + inset, y + i, span, 1))?;
                canvas.fill_rect(Rect::new(x + inset, y + h - 1 - i, span, 1))?;
            }
        }
        if h > 2 * r {
            canvas.fill_rect(Rect::new(x, y + r, w as u32, (h - 2 * r) as u32))?;
        }
        Ok(())
    })();
    canvas.set_draw_color(old_color);
    canvas.set_blend_mode(old_blend);
    result
}
