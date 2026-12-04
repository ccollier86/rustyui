//! Project independent horizontal shelf movement and reveal offscreen cards during focus traversal.
use super::Interaction;

impl Interaction {
    /// Apply a two-axis wheel gesture to the closest ancestor configured for each direction.
    pub(super) fn pan(&mut self, dx: f32, dy: f32) -> bool {
        let hit = self.wheel_pane();
        let x = self.axis_owner(hit, 0);
        let y = self.axis_owner(hit, 1);
        let horizontal = self.move_horizontal(x, f64::from(dx));
        self.move_vertical(y, f64::from(dy)) || horizontal
    }
    /// Move a pane by a fractional horizontal distance and cancel obsolete pointer captures.
    fn move_horizontal(&mut self, pane: usize, delta: f64) -> bool {
        if delta == 0.0 || !delta.is_finite() {
            return false;
        }
        let scroll = self.horizontal_mut(pane);
        let before = scroll.pixels();
        scroll.offset = (scroll.offset + delta).clamp(scroll.min.into(), scroll.max.into());
        let moved = before != scroll.pixels();
        if moved {
            self.pressed = None;
            self.outside_down = false;
        }
        moved
    }
    /// Reveal the focused interval horizontally from the innermost clip out.
    pub(super) fn reveal_horizontal(&mut self, node: usize) -> bool {
        let Some([x, _, w, _]) = self.viewport_box(node) else {
            return false;
        };
        let (mut left, mut right) = (x, x.saturating_add(w));
        let mut pane = self.panes.owner(node);
        let mut moved = false;
        loop {
            let (start, width) = if pane == 0 {
                (
                    0,
                    self.viewport
                        .map_or(0, |(w, _)| w.min(i32::MAX as u32) as i32),
                )
            } else {
                let [x, _, w, _] = self.viewport_box(self.panes.node(pane)).unwrap();
                (x, w)
            };
            let end = start.saturating_add(width);
            let delta = if left < start && right > end {
                0
            } else if left < start {
                left.saturating_sub(start)
            } else if right > end {
                left.saturating_sub(start).min(right.saturating_sub(end))
            } else {
                0
            };
            let before = self.horizontal(pane).pixels();
            moved |= self.move_horizontal(pane, delta.into());
            if pane == 0 {
                return moved;
            }
            let applied = self.horizontal(pane).pixels() - before;
            left = left.saturating_sub(applied).clamp(start, end);
            right = right.saturating_sub(applied).clamp(start, end);
            pane = self.panes.owner(self.panes.node(pane));
        }
    }
}
