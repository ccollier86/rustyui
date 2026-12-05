//! Retain the absolute horizontal time origin, vertical scroll and keyed remote cursor across frames.
use super::{Cursor, Lanes, Viewport};
use std::ops::Range;

/// Application-owned viewport and focus for a lane viewport.
#[derive(Clone, Debug)]
pub struct State {
    pub(super) window: Range<i64>,
    span: i64,
    pub(super) left: i64,
    pub(super) top: i64,
    pub(super) cursor: Option<Cursor>,
    pub(super) pan_remainder: i128,
    pan_width: i32,
}
impl State {
    /// Open a half-open loaded time window with a desired visible duration in application units.
    pub fn new(window: Range<i64>, visible_span: i64) -> Result<Self, String> {
        if window.is_empty() || visible_span <= 0 {
            return Err("axis range and visible duration must be positive".into());
        }
        Ok(Self {
            left: window.start,
            window,
            span: visible_span,
            top: 0,
            cursor: None,
            pan_remainder: 0,
            pan_width: 0,
        })
    }
    /// Replace the loaded time range atomically, preserving absolute focus and scroll wherever possible.
    pub fn set_window(&mut self, window: Range<i64>) -> Result<(), String> {
        if window.is_empty() {
            return Err("axis range must be positive".into());
        }
        self.window = window;
        self.left = self.clamp_left(self.left.into());
        if let Some(c) = &mut self.cursor {
            c.position = c.position.clamp(self.window.start, self.window.end - 1);
        }
        self.pan_remainder = 0;
        Ok(())
    }
    /// Return the loaded half-open range to use when requesting the visible projection.
    pub fn window(&self) -> Range<i64> {
        self.window.clone()
    }
    /// Return the actual visible duration, including the case where the loaded range is shorter.
    pub fn visible_span(&self) -> i64 {
        i128::from(self.span).min(i128::from(self.window.end) - i128::from(self.window.start))
            as i64
    }
    /// Return the left coordinate shared by the column header and lanes.
    pub fn start(&self) -> i64 {
        self.left
    }
    /// Clamp an absolute timeline origin to loaded data without overflowing near epoch limits.
    pub(super) fn clamp_left(&self, left: i128) -> i64 {
        left.clamp(
            self.window.start.into(),
            i128::from(self.window.end) - i128::from(self.visible_span()),
        ) as i64
    }
    /// Pan to an absolute left edge and discard any fractional wheel displacement.
    pub fn set_start(&mut self, position: i64) {
        self.left = self.clamp_left(position.into());
        self.pan_remainder = 0;
    }
    /// Scroll all schedule rows and the ruler together horizontally, or only the body vertically.
    pub fn pan_pixels(&mut self, data: &Lanes, view: Viewport, dx: i32, dy: i32) {
        let width = view.timeline_width();
        if dx != 0 && width > 0 {
            if self.pan_width != width {
                self.pan_remainder = 0;
                self.pan_width = width;
            }
            let units = i128::from(dx) * i128::from(self.visible_span()) + self.pan_remainder;
            let wanted = i128::from(self.left) + units / i128::from(width);
            self.left = self.clamp_left(wanted);
            self.pan_remainder = if i128::from(self.left) == wanted {
                units % i128::from(width)
            } else {
                0
            };
        }
        self.top = self
            .top
            .min(view.max_y(data.rows.len()))
            .saturating_add(i64::from(dy))
            .clamp(0, view.max_y(data.rows.len()));
    }
}
