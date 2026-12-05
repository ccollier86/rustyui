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
    let bounds = [x, y, w, h];
    let result = rustyui_canvas::rounded::visit_bands(bounds, radius, bounds, |[x, y, w, h]| {
        canvas.fill_rect(Rect::new(x, y, w as u32, h as u32))
    });
    canvas.set_draw_color(old_color);
    canvas.set_blend_mode(old_blend);
    result
}
