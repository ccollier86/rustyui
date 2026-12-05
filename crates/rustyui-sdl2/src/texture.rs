//! Draw host-owned textures with the compiled slot's crop, scale and scroll clipping.
use crate::SdlPainter;
use rustyui_canvas::{MediaSlot, ObjectFit, Painter};
use sdl2::{rect::Rect, render::Texture};

impl SdlPainter<'_> {
    /// Copy an existing cache or player texture into a visible slot without changing its ownership.
    pub fn paint_texture(
        &mut self,
        slot: MediaSlot<'_>,
        texture: &Texture<'_>,
    ) -> Result<(), String> {
        let [x, y, w, h] = slot.bounds;
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let info = texture.query();
        let (src, dst) = fit_rects(
            info.width,
            info.height,
            Rect::new(x, y, w as u32, h as u32),
            slot.fit,
        );
        if slot.radius == 0 {
            return self.with_clip(slot.clip, |p| p.canvas.copy(texture, src, dst));
        }
        if let Some(staging) = &mut self.software_image {
            return staging.draw(&mut self.canvas, self.creator, texture, src, dst, slot);
        }
        rustyui_canvas::rounded::visit_bands(slot.bounds, slot.radius, slot.clip, |band| {
            self.with_clip(band, |p| p.canvas.copy(texture, src, dst))
        })
    }
}

/// Compute a centered source crop for cover or a centered destination for contain.
fn fit_rects(sw: u32, sh: u32, dst: Rect, fit: ObjectFit) -> (Option<Rect>, Rect) {
    let dw = dst.width();
    let dh = dst.height();
    let wide = u64::from(sw) * u64::from(dh) > u64::from(sh) * u64::from(dw);
    let scale = |a: u32, b: u32, c: u32| {
        ((u64::from(a) * u64::from(b) + u64::from(c) / 2) / u64::from(c)).max(1) as u32
    };
    match fit {
        ObjectFit::Fill => (None, dst),
        ObjectFit::Cover => {
            let (w, h) = if wide {
                (scale(sh, dw, dh), sh)
            } else {
                (sw, scale(sw, dh, dw))
            };
            (
                Some(Rect::new(
                    ((sw - w) / 2) as i32,
                    ((sh - h) / 2) as i32,
                    w,
                    h,
                )),
                dst,
            )
        }
        ObjectFit::Contain => {
            let (w, h) = if wide {
                (dw, scale(dw, sh, sw))
            } else {
                (scale(dh, sw, sh), dh)
            };
            (
                None,
                Rect::new(
                    dst.x() + ((dw - w) / 2) as i32,
                    dst.y() + ((dh - h) / 2) as i32,
                    w,
                    h,
                ),
            )
        }
    }
}
