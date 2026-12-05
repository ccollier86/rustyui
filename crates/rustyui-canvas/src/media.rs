//! Hand compiled artwork and live surfaces to the host's existing texture cache or player.
use crate::{Face, Painter};

/// How to map a host image into its authored border box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectFit {
    /// Stretch to both dimensions.
    Fill,
    /// Crop centrally while keeping the source aspect ratio.
    Cover,
    /// Fit the whole frame centrally, retaining its aspect ratio.
    Contain,
}

/// Kind of asset requested by the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    /// Image cache lookup using the authored or bound source.
    Image,
    /// Live player lookup using the surface element's ID.
    Surface,
}

/// One visible media request in document paint order, with logical-pixel geometry.
#[derive(Clone, Copy, Debug)]
pub struct MediaSlot<'a> {
    /// Application resource key or surface id.
    pub source: &'a str,
    /// Authored alternative description.
    pub alt: &'a str,
    /// Image or player surface.
    pub kind: MediaKind,
    /// Full destination before scissoring.
    pub bounds: [i32; 4],
    /// Visible intersection with all scrollports and the window.
    pub clip: [i32; 4],
    /// Uniform image corner radius in logical pixels, applied before ancestor clipping.
    pub radius: u16,
    /// Source fitting rule for this slot.
    pub fit: ObjectFit,
}

impl MediaSlot<'_> {
    /// Test a logical point against the visible image shape, including its scrollport and rounded corners.
    pub fn contains(&self, x: i32, y: i32) -> bool {
        crate::rounded::contains(self.bounds, self.radius, self.clip, x, y)
    }
}

type Present<'a, P> = dyn FnMut(&mut P, MediaSlot<'_>) -> Result<(), String> + 'a;

/// Borrow an existing painter and handle host assets inline with the generated paint calls.
pub struct MediaPainter<'a, P> {
    painter: &'a mut P,
    clip: Option<[i32; 4]>,
    present: &'a mut Present<'a, P>,
}
impl<'a, P: Painter> MediaPainter<'a, P> {
    /// Attach a scoped presenter. Returning success without drawing keeps the authored fallback.
    pub fn new(painter: &'a mut P, present: &'a mut Present<'a, P>) -> Self {
        Self {
            painter,
            present,
            clip: None,
        }
    }
    /// Draw one primitive under the accumulated clip supplied by its generated view.
    fn clipped(&mut self, draw: impl FnOnce(&mut P) -> Result<(), String>) -> Result<(), String> {
        match self.clip {
            Some(rect) => self.painter.with_clip(rect, draw),
            None => draw(self.painter),
        }
    }
}

impl<P: Painter> Painter for MediaPainter<'_, P> {
    /// Forward a compiled icon under the same effective clip as other authored content.
    fn raster_icon(
        &mut self,
        b: [i32; 4],
        variants: &'static [crate::IconRaster],
        aspect: Option<f64>,
        ink: u32,
    ) -> Result<(), String> {
        self.clipped(|p| p.raster_icon(b, variants, aspect, ink))
    }
    /// Forward rounded and translucent backgrounds through the current clip.
    fn panel(&mut self, b: [i32; 4], r: u16, c: u32) -> Result<(), String> {
        self.clipped(|p| p.panel(b, r, c))
    }
    /// Deliver the visible asset to the application under its effective clip.
    fn media(&mut self, slot: MediaSlot<'_>) -> Result<(), String> {
        let clip = self
            .clip
            .map_or(slot.clip, |r| crate::interaction::intersect(r, slot.clip));
        self.painter
            .with_clip(clip, |p| (self.present)(p, MediaSlot { clip, ..slot }))
    }
    /// Preserve the same presenter while applying a nested clip.
    fn with_clip(
        &mut self,
        rect: [i32; 4],
        draw: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        let previous = self.clip;
        self.clip = Some(previous.map_or(rect, |r| crate::interaction::intersect(r, rect)));
        let result = draw(self);
        self.clip = previous;
        result
    }
    /// Use the wrapped font provider for intrinsic text layout independently of the active paint clip.
    fn measure_text(
        &mut self,
        face: Face,
        size: u16,
        text: &str,
        width: crate::TextWidth,
        lines: Option<u16>,
    ) -> Result<[f32; 2], String> {
        self.painter.measure_text(face, size, text, width, lines)
    }
    /// Forward editable glyph positions to the wrapped font provider.
    fn text_positions(
        &mut self,
        f: Face,
        s: u16,
        t: &str,
        out: &mut Vec<(usize, i32)>,
    ) -> Result<(), String> {
        self.painter.text_positions(f, s, t, out)
    }
    /// Forward bounded text to the host's native font measurements.
    fn ellipsized(
        &mut self,
        b: (i32, i32, u32),
        f: Face,
        s: u16,
        c: u32,
        t: &str,
    ) -> Result<(), String> {
        self.clipped(|p| p.ellipsized(b, f, s, c, t))
    }
    /// Forward a bounded paragraph to the same font provider as a single line.
    fn paragraph(
        &mut self,
        b: [i32; 4],
        lines: u16,
        f: Face,
        s: u16,
        c: u32,
        t: &str,
    ) -> Result<(), String> {
        self.clipped(|p| p.paragraph(b, lines, f, s, c, t))
    }
    /// Composite a modal backdrop using the wrapped host.
    fn backdrop(&mut self, b: (u32, u32)) -> Result<(), String> {
        self.clipped(|p| p.backdrop(b))
    }
    /// Forward a solid fill without modifying paint order.
    fn rect(&mut self, x: i32, y: i32, w: u32, h: u32, c: u32) -> Result<(), String> {
        self.clipped(|p| p.rect(x, y, w, h, c))
    }
    /// Forward a native text run.
    fn text(&mut self, x: i32, y: i32, f: Face, s: u16, c: u32, t: &str) -> Result<(), String> {
        self.clipped(|p| p.text(x, y, f, s, c, t))
    }
}
