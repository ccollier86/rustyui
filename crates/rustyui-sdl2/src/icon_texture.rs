//! Upload compiled icons once per renderer and density, then blit them using the active SDL clip.
use rustyui_canvas::{IconPixels, IconRaster, ObjectFit};
use sdl2::{
    pixels::PixelFormatEnum,
    rect::Rect,
    render::{BlendMode, ScaleMode, Texture, TextureCreator, WindowCanvas},
    video::WindowContext,
};
use std::collections::{hash_map::Entry, HashMap};

#[derive(Default)]
pub(crate) struct Icons<'a>(HashMap<usize, Texture<'a>>);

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
        contain: bool,
        ink: u32,
    ) -> Result<(), String> {
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let first = variants.first().ok_or("empty compiled icon table")?;
        if first.width == 0 || first.height == 0 {
            return Err("invalid compiled icon dimensions".into());
        }
        let bounds = Rect::new(x, y, w as u32, h as u32);
        let dst = if contain {
            super::texture::fit_rects(
                first.width.into(),
                first.height.into(),
                bounds,
                ObjectFit::Contain,
            )
            .1
        } else {
            bounds
        };
        let raster = select(variants, dst, canvas.scale()).ok_or("empty compiled icon table")?;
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
