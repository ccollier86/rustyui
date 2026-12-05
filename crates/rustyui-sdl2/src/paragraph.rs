//! Cache the visible lines of short overviews across redraws of a playing or scrolling page.
use ab_glyph::FontArc;
use rustyui_canvas::Face;
use std::{collections::VecDeque, rc::Rc};

#[derive(Default)]
pub(super) struct Paragraphs(VecDeque<Entry>);
struct Entry {
    dimensions: (u32, usize),
    font: (Face, u16),
    text: String,
    lines: Rc<[String]>,
}

impl Paragraphs {
    /// Measure a clamped paragraph or a single-line label using the same advances and cached breaks as paint.
    pub(super) fn measure(
        &mut self,
        font: &FontArc,
        face: Face,
        size: u16,
        text: &str,
        width: rustyui_canvas::TextWidth,
        lines: Option<u16>,
    ) -> Result<[f32; 2], String> {
        use rustyui_canvas::TextWidth;
        use unicode_segmentation::UnicodeSegmentation;
        let text = if lines.is_some() {
            crate::line_fit::collapsed(text)
        } else {
            text.into()
        };
        if text.is_empty() {
            return Ok([0., 0.]);
        }
        let natural = crate::line_fit::advance(font, size, &text)?;
        let used = match width {
            TextWidth::AtMost(w) => natural.min(w.max(0.)),
            TextWidth::MinContent if lines.is_some() => {
                text.graphemes(true).try_fold(0f32, |acc, g| {
                    crate::line_fit::advance(font, size, g).map(|w| acc.max(w))
                })?
            }
            _ => natural,
        };
        let count = match lines {
            Some(limit) if limit > 1 && natural > used => self
                .lines(
                    font,
                    face,
                    size,
                    used.round() as u32,
                    usize::from(limit),
                    &text,
                )?
                .len(),
            _ => 1,
        };
        Ok([used, f32::from(size) * count as f32])
    }

    /// Reuse measured lines for the same font, width, clamp and string, with a bounded memory footprint.
    pub fn lines(
        &mut self,
        font: &FontArc,
        face: Face,
        size: u16,
        width: u32,
        count: usize,
        text: &str,
    ) -> Result<Rc<[String]>, String> {
        const MAX_BYTES: usize = 1024;
        const MAX_ENTRIES: usize = 32;
        let key = (width, count);
        if text.len() <= MAX_BYTES {
            if let Some(entry) = self
                .0
                .iter()
                .find(|e| e.dimensions == key && e.font == (face, size) && e.text == text)
            {
                return Ok(Rc::clone(&entry.lines));
            }
        }
        let lines: Rc<[String]> = crate::line_fit::wrap(font, size, text, width, count)?.into();
        if text.len() <= MAX_BYTES {
            if self.0.len() == MAX_ENTRIES {
                self.0.pop_back();
            }
            self.0.push_front(Entry {
                dimensions: key,
                font: (face, size),
                text: text.into(),
                lines: Rc::clone(&lines),
            });
        }
        Ok(lines)
    }
}
