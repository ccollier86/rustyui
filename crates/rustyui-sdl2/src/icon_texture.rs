//! Upload compiled icons once per renderer and density, then blit them using the active SDL clip.
use rustyui_canvas::{IconPixels, IconRaster};
use sdl2::{
    pixels::PixelFormatEnum,
    rect::Rect,
    render::{BlendMode, ScaleMode, Texture, TextureCreator, WindowCanvas},
    video::WindowContext,
};
use std::collections::{hash_map::Entry, HashMap};

#[derive(Default)]
pub(crate) struct Icons<'a>(HashMap<usize, Texture<'a>>);

/// Center the original viewBox ratio before snapping the logical destination to pixels.
fn contained(bounds: Rect, aspect: f64) -> Rect {
    let w = bounds.width();
    let h = bounds.height();
    let width = (f64::from(h) * aspect).round().clamp(1.0, f64::from(w)) as u32;
    let height = (f64::from(w) / aspect).round().clamp(1.0, f64::from(h)) as u32;
    Rect::new(
        bounds.x().saturating_add(((w - width) / 2) as i32),
        bounds.y().saturating_add(((h - height) / 2) as i32),
        width,
        height,
    )
}

/// Select the smallest bitmap that covers both physical destination dimensions.
fn select(
    variants: &'static [IconRaster],
    dst: Rect,
    scale: (f32, f32),
) -> Option<&'static IconRaster> {
    let w = dst.width() as f32 * scale.0;
    let h = dst.height() as f32 * scale.1;
    variants
        .iter()
        .find(|v| f32::from(v.width) >= w && f32::from(v.height) >= h)
        .or_else(|| variants.last())
}

/// Convert masks for SDL on first use and preserve straight alpha for fixed-color art.
fn upload<'a>(
    creator: &'a TextureCreator<WindowContext>,
    raster: &IconRaster,
) -> Result<Texture<'a>, String> {
    let width = u32::from(raster.width);
    let height = u32::from(raster.height);
    let area = usize::from(raster.width) * usize::from(raster.height);
    let expanded;
    let pixels = match raster.pixels {
        IconPixels::Alpha(bytes) if bytes.len() == area => {
            expanded = bytes
                .iter()
                .flat_map(|&a| [255, 255, 255, a])
                .collect::<Vec<_>>();
            &expanded
        }
        IconPixels::Rgba(bytes) if Some(bytes.len()) == area.checked_mul(4) => bytes,
        _ => return Err("invalid compiled icon pixel count".into()),
    };
    let mut texture = creator
        .create_texture_static(PixelFormatEnum::RGBA32, width, height)
        .map_err(|e| e.to_string())?;
    texture
        .update(None, pixels, usize::from(raster.width) * 4)
        .map_err(|e| e.to_string())?;
    texture.set_blend_mode(BlendMode::Blend);
    texture.set_scale_mode(ScaleMode::Linear);
    Ok(texture)
}

impl<'a> Icons<'a> {
    /// Fit an immutable asset into a layout box, reuse its texture and modulate monochrome ink.
    pub(crate) fn paint(
        &mut self,
        canvas: &mut WindowCanvas,
        creator: &'a TextureCreator<WindowContext>,
        [x, y, w, h]: [i32; 4],
        variants: &'static [IconRaster],
        aspect: Option<f64>,
        ink: u32,
    ) -> Result<(), String> {
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let bounds = Rect::new(x, y, w as u32, h as u32);
        if aspect.is_some_and(|r| !r.is_finite() || r <= 0.0) {
            return Err("invalid icon aspect ratio".into());
        }
        let dst = aspect.map_or(bounds, |ratio| contained(bounds, ratio));
        let raster = select(variants, dst, canvas.scale()).ok_or("empty compiled icon table")?;
        if raster.width == 0 || raster.height == 0 {
            return Err("invalid compiled icon dimensions".into());
        }
        let key = std::ptr::from_ref(raster) as usize;
        let texture = match self.0.entry(key) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(upload(creator, raster)?),
        };
        if matches!(raster.pixels, IconPixels::Alpha(_)) {
            let [_, r, g, b] = ink.to_be_bytes();
            texture.set_color_mod(r, g, b);
        }
        canvas.copy(texture, None, dst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    /// Keep the source ratio on resize and select a density from physical demand on both axes.
    fn icon_resolution_follows_destination_and_renderer_scale() {
        static LEVELS: [IconRaster; 2] = [
            IconRaster {
                width: 24,
                height: 12,
                pixels: IconPixels::Alpha(&[]),
            },
            IconRaster {
                width: 48,
                height: 24,
                pixels: IconPixels::Alpha(&[]),
            },
        ];
        let dst = contained(Rect::new(10, 4, 24, 24), 2.0);
        assert_eq!(dst, Rect::new(10, 10, 24, 12));
        for (scale, expected) in [
            ((1.0, 1.0), 24),
            ((1.0, 1.5), 48),
            ((2.0, 2.0), 48),
            ((3.0, 3.0), 48),
        ] {
            assert_eq!(select(&LEVELS, dst, scale).unwrap().width, expected);
        }
        // A larger box uses the unrounded viewBox ratio, even when neither raster can cover it.
        assert_eq!(
            contained(Rect::new(0, 0, 101, 101), 2.5),
            Rect::new(0, 30, 101, 40)
        );
    }
}
