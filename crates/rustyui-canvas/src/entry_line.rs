//! Map measured grapheme boundaries to pointer targets and the visible single-line text slice.
use crate::{Face, Painter};
use std::ops::Range;

#[derive(Default)]
pub(crate) struct Line {
    cuts: Vec<(usize, i32)>,
    size: u16,
    pub scroll: i32,
    pub dirty: bool,
}
impl Line {
    /// Measure changed text once; repeated paints and caret moves reuse the advances.
    pub fn measure(&mut self, p: &mut impl Painter, size: u16, text: &str) -> Result<(), String> {
        if self.dirty || self.size != size || self.cuts.is_empty() {
            self.dirty = true;
            self.cuts.clear();
            self.cuts.push((0, 0));
            p.text_positions(Face::Sans, size, text, &mut self.cuts)?;
            self.size = size;
            self.dirty = false;
        }
        Ok(())
    }
    /// Return the advance at a UTF-8 byte position.
    pub fn x(&self, byte: usize) -> i32 {
        let i = self.cuts.partition_point(|(b, _)| *b <= byte);
        self.cuts.get(i.saturating_sub(1)).map_or(0, |p| p.1)
    }
    /// Convert a viewport-relative pointer position to the nearest grapheme boundary.
    pub fn byte_at(&self, x: i32) -> usize {
        let x = x.saturating_add(self.scroll);
        let i = self.cuts.partition_point(|(_, w)| *w < x);
        let before = self.cuts[i.saturating_sub(1)];
        let after = self.cuts.get(i).copied().unwrap_or(before);
        if x.abs_diff(before.1) < x.abs_diff(after.1) {
            before.0
        } else {
            after.0
        }
    }
    /// Reveal the caret and clamp the scroll after deleting text or resizing the field.
    pub fn reveal(&mut self, caret: usize, width: i32) {
        let x = self.x(caret);
        let span = (width - 2).max(0);
        self.scroll = self
            .scroll
            .clamp(x.saturating_sub(span).max(0), x.max(0))
            .min((self.cuts.last().map_or(0, |p| p.1) - span).max(0));
    }
    /// Return only graphemes intersecting the field so a long paste never creates a full-width texture.
    pub fn visible(&self, width: i32) -> Range<usize> {
        let start = self
            .cuts
            .partition_point(|(_, w)| *w <= self.scroll)
            .saturating_sub(1);
        let end = self
            .cuts
            .partition_point(|(_, w)| *w < self.scroll.saturating_add(width));
        self.cuts[start].0..self.cuts[end.min(self.cuts.len() - 1)].0
    }
}
