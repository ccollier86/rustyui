//! Apply wheel and keyboard motion and reveal focus through a chain of scrollable ancestors.
use super::Interaction;
use crate::{Page, PageGeometry};
use std::ops::RangeInclusive;

#[derive(Default)]
pub(super) struct ScrollAxis {
    pub(super) min: i32,
    pub(super) max: i32,
    pub(super) offset: f64,
}

impl ScrollAxis {
    /// Clamp a retained fractional position when the reachable content extent changes.
    pub(super) fn set_range(&mut self, range: RangeInclusive<i32>) {
        self.min = (*range.start()).min(0);
        self.max = (*range.end()).max(0);
        self.offset = self.offset.clamp(self.min.into(), self.max.into());
    }

    /// Keep a pre-measure offset when only range clamping displaced it, or honor intervening user movement.
    #[cfg(feature = "responsive")]
    pub(super) fn retained_offset(&self, saved: f64) -> f64 {
        if self.offset == saved.clamp(self.min.into(), self.max.into()) {
            saved
        } else {
            self.offset
        }
    }

    /// Round the accumulated input only when computing actual paint or input positions.
    pub(super) fn pixels(&self) -> i32 {
        self.offset.round() as i32
    }
}

impl Interaction {
    /// Install a successful layout, clamping each scrollport independently.
    pub(super) fn install_geometry(&mut self, geometry: PageGeometry) {
        #[cfg(feature = "responsive")]
        self.capture_text_scroll();
        self.thumb_grab = None;
        self.rectangles = geometry.boxes;
        self.panes.install(geometry.panes, geometry.owners);
        self.scroll.set_range(geometry.scroll_y);
        self.horizontal.set_range(geometry.scroll_x);
        self.sticky = geometry.sticky;
        self.position_sticky();
    }

    /// Read the root's horizontal offset in logical pixels.
    pub fn scroll_x(&self) -> i32 {
        self.horizontal.pixels()
    }
    /// Read the root's current scroll offset in logical pixels.
    pub fn scroll_y(&self) -> i32 {
        self.scroll.pixels()
    }

    /// Return the original projected box for painting if any part survives ancestor and window clipping.
    pub fn paint_bounds(&self, node: usize) -> Result<Option<[i32; 4]>, String> {
        let rect = self.bounds(node)?;
        let [x, y, w, h] = self.clip_box(node, rect);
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

    /// Move one scrollport by logical pixels and cancel a press when its target moves.
    pub(super) fn move_vertical(&mut self, pane: usize, delta: f64) -> bool {
        if !delta.is_finite() {
            return false;
        }
        let s = self.scroll_for_mut(pane);
        let before = s.pixels();
        s.offset = (s.offset + delta).clamp(s.min.into(), s.max.into());
        let moved = before != s.pixels();
        if moved {
            self.position_sticky();
            self.pressed = None;
            self.outside_down = false;
        }
        moved
    }

    /// Move the root scrollbar independently of the pointer's current pane.
    pub(super) fn move_scroll(&mut self, delta: f64) -> bool {
        self.move_vertical(0, delta)
    }

    /// Scroll the container under the pointer, consuming motion at its edges.
    pub(super) fn wheel(&mut self, pixels: f32) -> bool {
        self.pan(0.0, pixels)
    }

    /// Jump the virtual list to the opposite end of its root when keyboard focus wraps.
    pub(super) fn move_to_root_edge(&mut self, end: bool) -> bool {
        let edge = if end {
            self.scroll.max
        } else {
            self.scroll.min
        };
        self.move_scroll(f64::from(edge) - self.scroll.offset)
    }

    /// Send navigation keys to the focused control's nearest scrollable ancestor.
    pub(super) fn scroll_key(&mut self, page: &Page<'_>, input: crate::Input) -> bool {
        use crate::Input;
        let pane = self
            .focus
            .and_then(|b| self.button_node(page, b))
            .map_or(0, |n| self.panes.owner(n));
        let pane = self.axis_owner(pane, 1);
        let scroll = self.scroll_for(pane);
        let height = if pane == 0 {
            self.viewport.map_or(0.0, |(_, h)| f64::from(h))
        } else {
            f64::from(self.rectangles[self.panes.node(pane)][3])
        };
        let delta = match input {
            Input::PageDown => height,
            Input::PageUp => -height,
            Input::TabEdge(false) => f64::from(scroll.min) - scroll.offset,
            Input::TabEdge(true) => f64::from(scroll.max) - scroll.offset,
            Input::Vertical(true) => -40.0,
            Input::Vertical(false) => 40.0,
            _ => return false,
        };
        self.move_vertical(pane, delta)
    }

    /// Reveal the focused box from the innermost pane out, moving an ancestor only when needed.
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
        let (mut top, mut bottom) = (i64::from(y), i64::from(y) + i64::from(h));
        let mut pane = self.panes.owner(node);
        let mut moved = self.reveal_horizontal(node);
        loop {
            let (start, end) = if pane == 0 {
                (0, self.viewport.map_or(0, |(_, h)| i64::from(h)))
            } else {
                let [_, py, _, ph] = self
                    .viewport_box(self.panes.node(pane))
                    .expect("installed pane");
                (i64::from(py), i64::from(py) + i64::from(ph))
            };
            let delta = if top < start && bottom > end {
                0
            } else if top < start {
                top - start
            } else if bottom > end {
                (top - start).min(bottom - end)
            } else {
                0
            };
            let before = self.scroll_for(pane).pixels();
            moved |= self.move_vertical(pane, delta as f64);
            if pane == 0 {
                return moved;
            }
            let applied = i64::from(self.scroll_for(pane).pixels()) - i64::from(before);
            top = (top - applied).clamp(start, end);
            bottom = (bottom - applied).clamp(start, end);
            pane = self.panes.owner(self.panes.node(pane));
        }
    }
}
