//! Load system fonts and rasterize one native label with a CSS-sized line box.
use ab_glyph::{point, Font, FontArc, PxScale, ScaleFont};
use rustyui_canvas::Face;

#[derive(Default)]
pub struct Typefaces {
    loaded: std::collections::HashMap<Face, FontArc>,
}

pub struct Ink {
    pub dx: i32,
    pub dy: i32,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Typefaces {
    /// Resolve only the native faces actually used by the view, with explicit collection indexes.
    pub(super) fn font(&mut self, face: Face) -> Result<&FontArc, String> {
        use std::collections::hash_map::Entry;
        #[cfg(target_os = "macos")]
        let (dir, name, index) = match face {
            Face::Sans => ("/System/Library/Fonts/Supplemental", "Arial.ttf", 0),
            Face::Bold => ("/System/Library/Fonts/Supplemental", "Arial Bold.ttf", 0),
            Face::Mono => ("/System/Library/Fonts", "Menlo.ttc", 0),
            Face::MonoBold => ("/System/Library/Fonts", "Menlo.ttc", 1),
        };
        #[cfg(not(target_os = "macos"))]
        let (dir, name, index) = (
            "/usr/share/fonts/truetype/dejavu",
            match face {
                Face::Sans => "DejaVuSans.ttf",
                Face::Bold => "DejaVuSans-Bold.ttf",
                Face::Mono => "DejaVuSansMono.ttf",
                Face::MonoBold => "DejaVuSansMono-Bold.ttf",
            },
            0,
        );
        match self.loaded.entry(face) {
            Entry::Occupied(e) => Ok(e.into_mut()),
            Entry::Vacant(e) => {
                let path = std::path::Path::new(dir).join(name);
                let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                let font = ab_glyph::FontVec::try_from_vec_and_index(bytes, index)
                    .map_err(|e| e.to_string())?;
                Ok(e.insert(FontArc::new(font)))
            }
        }
    }

    /// Shape the demo's single-line Latin text with pair kerning and rasterize its coverage.
    pub fn ink(&mut self, face: Face, size: u16, text: &str) -> Result<Ink, String> {
        let font = self.font(face)?;
        let px = f32::from(size);
        let scale = PxScale::from(
            px * font.height_unscaled() / font.units_per_em().ok_or("missing font em metrics")?,
        );
        let scaled = font.as_scaled(scale);
        let baseline = scaled.ascent() + (px - scaled.height()) / 2.0;
        let mut pen = 0.0;
        let mut last = None;
        let mut outlines = Vec::new();
        for c in text.chars() {
            let id = font.glyph_id(c);
            if let Some(prev) = last {
                pen += scaled.kern(prev, id);
            }
            if let Some(o) =
                font.outline_glyph(id.with_scale_and_position(scale, point(pen, baseline)))
            {
                outlines.push(o);
            }
            pen += scaled.h_advance(id);
            last = Some(id);
        }
        let dx = outlines
            .iter()
            .map(|o| o.px_bounds().min.x as i32)
            .min()
            .unwrap_or(0);
        let dy = outlines
            .iter()
            .map(|o| o.px_bounds().min.y as i32)
            .min()
            .unwrap_or(0);
        let w = (outlines
            .iter()
            .map(|o| o.px_bounds().max.x as i32)
            .max()
            .unwrap_or(1)
            - dx)
            .max(1) as u32;
        let h = (outlines
            .iter()
            .map(|o| o.px_bounds().max.y as i32)
            .max()
            .unwrap_or(1)
            - dy)
            .max(1) as u32;
        let bytes = (w as usize)
            .checked_mul(h as usize)
            .and_then(|n| n.checked_mul(4))
            .filter(|n| *n <= 32 * 1024 * 1024)
            .ok_or("label exceeds the texture budget")?;
        let mut rgba = vec![0; bytes];
        for o in outlines {
            let r = o.px_bounds();
            let x0 = (r.min.x as i32 - dx) as usize;
            let y0 = (r.min.y as i32 - dy) as usize;
            o.draw(|x, y, a| {
                let i = 4 * ((y0 + y as usize) * w as usize + x0 + x as usize);
                rgba[i..i + 3].fill(255);
                let old = f32::from(rgba[i + 3]) / 255.0;
                rgba[i + 3] = ((a + old * (1.0 - a)) * 255.0).round() as u8;
            });
        }
        Ok(Ink {
            dx,
            dy,
            width: w,
            height: h,
            rgba,
        })
    }
}
