//! Stage the fitted pixels once on SDL software renderers so individual round-corner scissors cannot shift texture samples.
use rustyui_canvas::MediaSlot;
use sdl2::{
    pixels::PixelFormatEnum,
    rect::Rect,
    render::{ClippingRect, Texture, TextureCreator, WindowCanvas},
    sys,
    video::WindowContext,
};

/// One reusable scratch texture per software canvas, sized for the visible part of the fitted image.
#[derive(Default)]
pub(super) struct SoftwareImage<'a>(Option<Texture<'a>>);

/// Set SDL's original blend value, including custom modes outside the high-level enum, and report renderer failures.
fn set_blend(texture: &Texture<'_>, mode: sys::SDL_BlendMode) -> Result<(), String> {
    // SAFETY: the borrowed texture is live on its owning SDL thread; SDL owns the mode state.
    if unsafe { sys::SDL_SetTextureBlendMode(texture.raw(), mode) } == 0 {
        Ok(())
    } else {
        Err(sdl2::get_error())
    }
}

/// Capture the original source blend operation so staging preserves straight alpha and restores the host texture.
struct SourceBlend<'a, 't> {
    texture: &'a Texture<'t>,
    mode: sys::SDL_BlendMode,
}
impl<'a, 't> SourceBlend<'a, 't> {
    /// Temporarily disable compositing while sampling into the intermediate target.
    fn suspend(texture: &'a Texture<'t>) -> Result<Self, String> {
        let mut mode = sys::SDL_BlendMode::SDL_BLENDMODE_NONE;
        // SAFETY: the texture and output are valid for this synchronous SDL call.
        if unsafe { sys::SDL_GetTextureBlendMode(texture.raw(), &mut mode) } != 0 {
            return Err(sdl2::get_error());
        }
        set_blend(texture, sys::SDL_BlendMode::SDL_BLENDMODE_NONE)?;
        Ok(Self { texture, mode })
    }
}
impl Drop for SourceBlend<'_, '_> {
    /// Restore the previously accepted mode, including when a target switch or sample fails.
    fn drop(&mut self) {
        let _ = set_blend(self.texture, self.mode);
    }
}

impl<'a> SoftwareImage<'a> {
    /// Scale through the ordinary rectangular path once, then composite unscaled pixels through the rounded bands.
    pub(super) fn draw(
        &mut self,
        canvas: &mut WindowCanvas,
        creator: &'a TextureCreator<WindowContext>,
        texture: &Texture<'_>,
        src: Option<Rect>,
        dst: Rect,
        slot: MediaSlot<'_>,
    ) -> Result<(), String> {
        let [x, y, w, h] = slot.clip;
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let old_clip = canvas.clip_rect();
        let effective = old_clip
            .intersection(Rect::new(x, y, w as u32, h as u32).into())
            .intersection(dst.into());
        let ClippingRect::Some(visible) = effective else {
            return Ok(());
        };
        let (sx, sy) = canvas.scale();
        let w = (visible.width() as f32 * sx) as u32;
        let h = (visible.height() as f32 * sy) as u32;
        if w == 0 || h == 0 {
            return Ok(());
        }
        if self.0.as_ref().is_none_or(|t| {
            let q = t.query();
            q.width < w || q.height < h
        }) {
            self.0 = Some(
                creator
                    .create_texture_target(PixelFormatEnum::RGBA32, w, h)
                    .map_err(|e| e.to_string())?,
            );
        }
        let staged = self.0.as_mut().expect("allocated software image target");
        let translated = Rect::new(
            ((dst.x() as f32 * sx) as i32).saturating_sub((visible.x() as f32 * sx) as i32),
            ((dst.y() as f32 * sy) as i32).saturating_sub((visible.y() as f32 * sy) as i32),
            (dst.width() as f32 * sx) as u32,
            (dst.height() as f32 * sy) as u32,
        );
        {
            let saved = SourceBlend::suspend(texture)?;
            set_blend(staged, saved.mode)?;
            let mut copied = Ok(());
            canvas
                .with_texture_canvas(staged, |target| {
                    copied = target.copy(texture, src, translated);
                })
                .map_err(|e| e.to_string())?;
            copied?;
        }
        let sample = Rect::new(0, 0, w, h);
        let clip = [
            visible.x(),
            visible.y(),
            visible.width() as i32,
            visible.height() as i32,
        ];
        let result =
            rustyui_canvas::rounded::visit_bands(slot.bounds, slot.radius, clip, |[x, y, w, h]| {
                canvas.set_clip_rect(Rect::new(x, y, w as u32, h as u32));
                canvas.copy(staged, sample, visible)
            });
        canvas.set_clip_rect(old_clip);
        result
    }
}
