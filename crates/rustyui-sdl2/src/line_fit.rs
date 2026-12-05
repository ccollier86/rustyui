//! Fit native single-line labels at varying widths while reusing grapheme and glyph measurements.
use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use rustyui_canvas::Face;
use std::{borrow::Cow, collections::VecDeque};
use unicode_segmentation::UnicodeSegmentation;

const MAX_LABELS: usize = 64;
const MAX_CACHEABLE_BYTES: usize = 512;

#[derive(Default)]
pub(super) struct LineFitter {
    entries: VecDeque<Entry>,
}
struct Entry {
    face: Face,
    size: u16,
    text: String,
    line: Line,
}
struct Line {
    width: f32,
    ellipsis: f32,
    cuts: Vec<(usize, f32)>,
}

impl Line {
    /// Measure native grapheme boundaries. A width limit lets oversized, uncached labels stop at the first overflow.
    fn measure(font: &FontArc, size: u16, text: &str, limit: Option<f32>) -> Result<Self, String> {
        let font = scaled(font, size)?;
        let ellipsis = font.glyph_id('…');
        let mut line = Self {
            width: 0.0,
            ellipsis: font.h_advance(ellipsis),
            cuts: Vec::new(),
        };
        let mut previous = None;
        for (start, cluster) in text.grapheme_indices(true) {
            for ch in cluster.chars() {
                let glyph = font.glyph_id(ch);
                line.width +=
                    previous.map_or(0.0, |prev| font.kern(prev, glyph)) + font.h_advance(glyph);
                previous = Some(glyph);
            }
            if limit.is_some_and(|limit| line.width > limit) {
                break;
            }
            let with_mark =
                line.width + previous.map_or(0.0, |last| font.kern(last, ellipsis)) + line.ellipsis;
            line.cuts.push((start + cluster.len(), with_mark));
        }
        Ok(line)
    }
    /// Borrow a label that fits, or return its longest fitting grapheme prefix followed by an ellipsis.
    fn fit<'a>(&self, text: &'a str, width: f32) -> Cow<'a, str> {
        if self.width <= width {
            return text.into();
        }
        if self.ellipsis > width {
            return "".into();
        }
        let cut = self
            .cuts
            .iter()
            .rev()
            .find(|(_, w)| *w <= width)
            .map_or(0, |(end, _)| *end);
        format!("{}…", &text[..cut]).into()
    }
}

/// Scale the selected font to the authored CSS pixel size.
fn scaled(font: &FontArc, size: u16) -> Result<ab_glyph::PxScaleFont<&FontArc>, String> {
    let scale = PxScale::from(
        f32::from(size) * font.height_unscaled()
            / font.units_per_em().ok_or("missing font em metrics")?,
    );
    Ok(font.as_scaled(scale))
}
/// Measure the advance of a native label without allocating glyph or cut-point storage.
pub(super) fn advance(font: &FontArc, size: u16, text: &str) -> Result<f32, String> {
    let scaled = scaled(font, size)?;
    let mut previous = None;
    let mut advance = 0.;
    for ch in text.chars() {
        let glyph = scaled.glyph_id(ch);
        advance += previous.map_or(0., |p| scaled.kern(p, glyph)) + scaled.h_advance(glyph);
        previous = Some(glyph);
    }
    Ok(advance)
}
/// Record grapheme ends and advances for clipping, caret placement, and pointer selection.
pub(super) fn text_positions(
    font: &FontArc,
    size: u16,
    text: &str,
    out: &mut Vec<(usize, i32)>,
) -> Result<(), String> {
    let font = scaled(font, size)?;
    let mut previous = None;
    let mut width = 0.0;
    for (start, cluster) in text.grapheme_indices(true) {
        for ch in cluster.chars() {
            let glyph = font.glyph_id(ch);
            width += previous.map_or(0.0, |prev| font.kern(prev, glyph)) + font.h_advance(glyph);
            previous = Some(glyph);
        }
        out.push((start + cluster.len(), width.round() as i32));
    }
    Ok(())
}
impl LineFitter {
    /// Fit a string using the SDL host's font. Cache entries depend on the face, size and content across resizes.
    pub(super) fn fit<'a>(
        &mut self,
        face: Face,
        size: u16,
        text: &'a str,
        width: u32,
        font: &FontArc,
    ) -> Result<Cow<'a, str>, String> {
        let width = width as f32;
        if text.len() > MAX_CACHEABLE_BYTES {
            return Ok(Line::measure(font, size, text, Some(width))?.fit(text, width));
        }
        if let Some(entry) = self
            .entries
            .iter()
            .find(|e| e.face == face && e.size == size && e.text == text)
        {
            return Ok(entry.line.fit(text, width));
        }
        let line = Line::measure(font, size, text, None)?;
        let fitted = line.fit(text, width);
        if self.entries.len() == MAX_LABELS {
            self.entries.pop_back();
        }
        self.entries.push_front(Entry {
            face,
            size,
            text: text.into(),
            line,
        });
        Ok(fitted)
    }
}

mod wrapping;
pub(super) use wrapping::{collapsed, wrap};
#[cfg(test)]
mod tests;
