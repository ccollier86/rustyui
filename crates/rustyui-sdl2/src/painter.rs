//! Adapt compiled drawing calls to the host SDL2 canvas and reuse native text textures.
use crate::typeface::Typefaces;
use rustyui_canvas::{Face, Painter};
use sdl2::{
    pixels::{Color, PixelFormatEnum},
    rect::Rect,
    render::{BlendMode, Texture, TextureCreator, WindowCanvas},
    video::WindowContext,
};
use std::collections::HashMap;

struct Label<'a> {
    texture: Texture<'a>,
    dx: i32,
    dy: i32,
    w: u32,
    h: u32,
}

/// Paint native rectangles and cached text textures in the host canvas's logical coordinates.
pub struct SdlPainter<'a> {
    /// The SDL canvas owned by this painter.
    pub canvas: WindowCanvas,
    creator: &'a TextureCreator<WindowContext>,
    fonts: Typefaces,
    fitter: crate::line_fit::LineFitter,
    paragraphs: crate::paragraph::Paragraphs,
    icons: crate::icon_texture::Icons<'a>,
    labels: HashMap<(Face, u16), HashMap<String, Label<'a>>>,
}

impl<'a> SdlPainter<'a> {
    /// Attach to an already-created canvas and allocate the per-host text cache.
    pub fn new(canvas: WindowCanvas, creator: &'a TextureCreator<WindowContext>) -> Self {
        Self {
            canvas,
            creator,
            fonts: Typefaces::default(),
            fitter: Default::default(),
            paragraphs: Default::default(),
            icons: Default::default(),
            labels: HashMap::new(),
        }
    }
}

/// Split a packed CSS color into SDL channels.
fn channels(rgb: u32) -> (u8, u8, u8) {
    ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

impl Painter for SdlPainter<'_> {
    /// Draw a cached density-appropriate icon into its logical box using the existing SDL renderer.
    fn raster_icon(
        &mut self,
        b: [i32; 4],
        variants: &'static [rustyui_canvas::IconRaster],
        aspect: Option<f64>,
        ink: u32,
    ) -> Result<(), String> {
        self.icons
            .paint(&mut self.canvas, self.creator, b, variants, aspect, ink)
    }
    /// Intersect the pane with the caller's scissor and restore it even if drawing returns an error.
    fn with_clip(
        &mut self,
        [x, y, w, h]: [i32; 4],
        draw: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let old = self.canvas.clip_rect();
        self.canvas
            .set_clip_rect(old.intersection(Rect::new(x, y, w as u32, h as u32).into()));
        let result = draw(self);
        self.canvas.set_clip_rect(old);
        result
    }
    /// Composite a half-opaque black layer and restore the host's previous drawing state.
    fn backdrop(&mut self, (w, h): (u32, u32)) -> Result<(), String> {
        let blend = self.canvas.blend_mode();
        let color = self.canvas.draw_color();
        self.canvas.set_blend_mode(BlendMode::Blend);
        self.canvas.set_draw_color(Color::RGBA(0, 0, 0, 128));
        let result = self.canvas.fill_rect(Rect::new(0, 0, w, h));
        self.canvas.set_blend_mode(blend);
        self.canvas.set_draw_color(color);
        result
    }
    /// Resolve text extents from the same font and line breaks that the native painter will use.
    fn measure_text(
        &mut self,
        face: Face,
        size: u16,
        text: &str,
        width: Option<f32>,
        lines: u16,
    ) -> Result<[f32; 2], String> {
        if text.is_empty() {
            return Ok([0., 0.]);
        }
        let font = self.fonts.font(face)?;
        let natural = crate::line_fit::advance(font, size, text)?;
        let used = width.map_or(natural, |w| natural.min(w.max(0.)));
        let count = if lines > 1 && width.is_some_and(|w| natural > w) {
            self.paragraphs
                .lines(
                    font,
                    face,
                    size,
                    used.round() as u32,
                    usize::from(lines),
                    text,
                )?
                .len()
        } else {
            1
        };
        Ok([used, f32::from(size) * count as f32])
    }
    /// Measure editable graphemes using the same face and scale as native text painting.
    fn text_positions(
        &mut self,
        face: Face,
        size: u16,
        text: &str,
        out: &mut Vec<(usize, i32)>,
    ) -> Result<(), String> {
        crate::line_fit::text_positions(self.fonts.font(face)?, size, text, out)
    }
    /// Fit bounded text with the actual selected font before looking up its texture.
    fn ellipsized(
        &mut self,
        (x, y, width): (i32, i32, u32),
        face: Face,
        size: u16,
        rgb: u32,
        text: &str,
    ) -> Result<(), String> {
        if width == 0 {
            return Ok(());
        }
        let fitted = self
            .fitter
            .fit(face, size, text, width, self.fonts.font(face)?)?;
        let old = self.canvas.clip_rect();
        self.canvas
            .set_clip_rect(old.intersection(Rect::new(x, y, width, u32::from(size)).into()));
        let result = self.text(x, y, face, size, rgb, &fitted);
        self.canvas.set_clip_rect(old);
        result
    }
    /// Draw measured lines under one scissor, keeping the last visible line for the ellipsis.
    fn paragraph(
        &mut self,
        bounds: [i32; 4],
        limit: u16,
        face: Face,
        size: u16,
        rgb: u32,
        text: &str,
    ) -> Result<(), String> {
        let [x, y, w, h] = bounds;
        if w <= 0 || h <= 0 || size == 0 || limit == 0 {
            return Ok(());
        }
        let limit = usize::from(limit).min((h as usize).div_ceil(usize::from(size)));
        let lines =
            self.paragraphs
                .lines(self.fonts.font(face)?, face, size, w as u32, limit, text)?;
        self.with_clip(bounds, |p| {
            for (i, line) in lines.iter().enumerate() {
                p.text(
                    x,
                    y.saturating_add((i * usize::from(size)) as i32),
                    face,
                    size,
                    rgb,
                    line,
                )?;
            }
            Ok(())
        })
    }
    /// Paint a solid or translucent card with uniformly rounded corners.
    fn panel(&mut self, bounds: [i32; 4], radius: u16, rgba: u32) -> Result<(), String> {
        crate::panel::fill(&mut self.canvas, bounds, radius, rgba)
    }
    /// Fill the requested SDL rectangle in the current logical viewport.
    fn rect(&mut self, x: i32, y: i32, w: u32, h: u32, rgb: u32) -> Result<(), String> {
        if w == 0 || h == 0 {
            return Ok(());
        }
        let (r, g, b) = channels(rgb);
        self.canvas.set_draw_color(Color::RGB(r, g, b));
        self.canvas.fill_rect(Rect::new(x, y, w, h))
    }
    /// Rasterize a label on first use, then tint and copy its texture into the canvas.
    fn text(
        &mut self,
        x: i32,
        y: i32,
        face: Face,
        size: u16,
        rgb: u32,
        text: &str,
    ) -> Result<(), String> {
        let labels = self.labels.entry((face, size)).or_default();
        if !labels.contains_key(text) {
            let ink = self.fonts.ink(face, size, text)?;
            let mut texture = self
                .creator
                .create_texture_static(PixelFormatEnum::RGBA32, ink.width, ink.height)
                .map_err(|e| e.to_string())?;
            texture
                .update(None, &ink.rgba, ink.width as usize * 4)
                .map_err(|e| e.to_string())?;
            texture.set_blend_mode(BlendMode::Blend);
            if labels.len() >= 64 {
                labels.clear();
            }
            labels.insert(
                text.to_owned(),
                Label {
                    texture,
                    dx: ink.dx,
                    dy: ink.dy,
                    w: ink.width,
                    h: ink.height,
                },
            );
        }
        let label = labels.get_mut(text).expect("label inserted above");
        let (r, g, b) = channels(rgb);
        label.texture.set_color_mod(r, g, b);
        self.canvas.copy(
            &label.texture,
            None,
            Rect::new(x + label.dx, y + label.dy, label.w, label.h),
        )
    }
}
