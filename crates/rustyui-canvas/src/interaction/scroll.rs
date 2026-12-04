//! Track a responsive root's scroll position and project document geometry into the window.
use super::Interaction;
use crate::{Page, PageGeometry};

/// Scroll motion retains fractional input between logical pixel boundaries.
#[derive(Default)]
pub(super) struct VerticalScroll {
    pub(super) min: i32,
    pub(super) max: i32,
    pub(super) offset: f64,
}

impl Interaction {
    /// Install a successful layout, clamping the viewport to the new content extent.
    pub(super) fn install_geometry(&mut self, geometry: PageGeometry) {
        self.thumb_grab = None;
        self.rectangles = geometry.boxes;
        let (min, max) = geometry.scroll_y.into_inner();
        self.scroll.min = min.min(0);
        self.scroll.max = max.max(0);
        self.scroll.offset = self
            .scroll
            .offset
            .clamp(self.scroll.min as f64, self.scroll.max as f64);
    }

    /// Read the root's current scroll offset in logical pixels.
    pub fn scroll_y(&self) -> i32 {
        self.scroll.offset.round() as i32
    }

    /// Project one document rectangle to the viewport while keeping the root background stationary.
    pub(super) fn viewport_box(&self, node: usize) -> Option<[i32; 4]> {
        let [x, y, w, h] = *self.rectangles.get(node)?;
        let top = if node == 0 {
            y
        } else {
            y.saturating_sub(self.scroll_y())
        };
        Some([x, top, w, h])
    }

    /// Return a visible box for painting, skipping offscreen text shaping and filling.
    pub fn paint_bounds(&self, node: usize) -> Result<Option<[i32; 4]>, String> {
        let rect = self.bounds(node)?;
        let [x, y, w, h] = rect;
        let (vw, vh) = self
            .viewport
            .ok_or("resize the responsive page before drawing")?;
        let visible = w > 0
            && h > 0
            && x.saturating_add(w) > 0
            && y.saturating_add(h) > 0
            && i64::from(x) < i64::from(vw)
            && i64::from(y) < i64::from(vh);
        Ok(visible.then_some(rect))
    }

    /// Move the root viewport by logical pixels and cancel a pointer press when its target moves.
    pub(super) fn move_scroll(&mut self, delta: f64) -> bool {
        if !delta.is_finite() {
            return false;
        }
        let before = self.scroll_y();
        self.scroll.offset =
            (self.scroll.offset + delta).clamp(self.scroll.min as f64, self.scroll.max as f64);
        let moved = before != self.scroll_y();
        if moved {
            self.pressed = None;
            self.outside_down = false;
        }
        moved
    }

    /// Scroll by a host-supplied distance, returning whether the window needs repainting.
    pub(super) fn wheel(&mut self, pixels: f32) -> bool {
        self.move_scroll(f64::from(pixels))
    }

    /// Move one visible page, a keyboard line, or directly to either reachable edge.
    pub(super) fn scroll_key(&mut self, input: crate::Input) -> bool {
        use crate::Input;
        let distance = match input {
            Input::PageDown | Input::PageUp => {
                let h = self.viewport.map_or(0, |(_, h)| h) as f64;
                if matches!(input, Input::PageDown) {
                    h
                } else {
                    -h
                }
            }
            Input::TabEdge(false) => f64::from(self.scroll.min) - self.scroll.offset,
            Input::TabEdge(true) => f64::from(self.scroll.max) - self.scroll.offset,
            Input::Vertical(true) => -40.0,
            Input::Vertical(false) => 40.0,
            _ => return false,
        };
        self.move_scroll(distance)
    }

    /// Reveal keyboard focus by the smallest movement that brings its button into view.
    pub(super) fn reveal_focus(&mut self, page: &Page<'_>) -> bool {
        if !self.keyboard {
            return false;
        }
        let Some(node) = self.focus.and_then(|b| self.button_node(page, b)) else {
            return false;
        };
        let Some([_, y, _, h]) = self.viewport_box(node) else {
            return false;
        };
        let viewport = self.viewport.map_or(0, |(_, h)| h) as i64;
        let bottom = i64::from(y) + i64::from(h);
        let delta = if i64::from(y) < 0 && bottom > viewport {
            0
        } else if y < 0 {
            i64::from(y)
        } else if bottom > viewport {
            i64::from(y).min(bottom - viewport)
        } else {
            0
        };
        self.move_scroll(delta as f64)
    }
}
