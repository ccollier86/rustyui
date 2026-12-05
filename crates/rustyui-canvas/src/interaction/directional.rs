//! Move keyboard focus between eligible controls using their native rectangles and stable row identities.
use super::Interaction;
use crate::{Activation, Input, Page};

/// Navigation commands a TV application can override before native focus traversal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationKey {
    /// Move toward the previous horizontal item.
    Left,
    /// Move toward the next horizontal item.
    Right,
    /// Move to the row above.
    Up,
    /// Move to the row below.
    Down,
    /// Return to an enclosing view or dismiss the active layer.
    Back,
}

impl NavigationKey {
    /// Recognize the directional and Back inputs shared by keyboards, remotes and controllers.
    pub fn from_input(input: Input) -> Option<Self> {
        Some(match input {
            Input::Arrow(true) => Self::Left,
            Input::Arrow(false) => Self::Right,
            Input::Vertical(true) => Self::Up,
            Input::Vertical(false) => Self::Down,
            Input::Escape => Self::Back,
            _ => return None,
        })
    }
}

impl Interaction {
    /// Enable remote traversal and pre-dispatch navigation events for this mounted page.
    pub fn set_directional_navigation(&mut self, enabled: bool) {
        self.directional = enabled;
    }
    /// Report whether the host should offer navigation commands to the application.
    pub fn directional_navigation(&self) -> bool {
        self.directional
    }
    /// Return the stable identity of the currently focused control without activating it.
    pub fn focused_target(&self) -> Option<Activation> {
        self.focus.map(|i| self.target_at(i))
    }
    /// Focus the mounted control matching a generated action. Returns false if absent, hidden or disabled.
    pub fn focus_action<A: PartialEq, T: TryFrom<Activation>>(
        &mut self,
        page: &Page<'_>,
        lookup: impl Fn(T) -> Option<A>,
        wanted: A,
    ) -> bool {
        self.focus_matching(page, lookup, wanted, None)
    }
    /// Focus the specified occurrence of a child action, including all outer application keys.
    pub fn focus_row_action<A: PartialEq, T: TryFrom<Activation>>(
        &mut self,
        page: &Page<'_>,
        lookup: impl Fn(T) -> Option<A>,
        wanted: A,
        path: &[u64],
    ) -> bool {
        self.focus_matching(page, lookup, wanted, Some(path))
    }
    /// Resolve and reveal one eligible action with an optional nested path filter.
    fn focus_matching<A: PartialEq, T: TryFrom<Activation>>(
        &mut self,
        page: &Page<'_>,
        lookup: impl Fn(T) -> Option<A>,
        wanted: A,
        path: Option<&[u64]>,
    ) -> bool {
        let found = (0..self.button_count(page)).find(|&i| {
            path.is_none_or(|p| self.row_path(i) == Some(p))
                && self.eligible(page, i)
                && self.target_at(i).action(&lookup).as_ref() == Some(&wanted)
        });
        if let Some(i) = found {
            self.focus_button(page, i);
            self.focus_anchor = None;
            true
        } else {
            false
        }
    }
    /// Resolve one mounted control to its template index and optional record key.
    pub(super) fn target_at(&self, i: usize) -> Activation {
        self.row_target(i).unwrap_or(Activation {
            control: i,
            key: None,
        })
    }
    /// Move focus alone, clearing any armed press and revealing the destination.
    fn focus_button(&mut self, page: &Page<'_>, i: usize) {
        self.keyboard = true;
        self.focus = Some(i);
        self.space = None;
        self.pressed = None;
        self.reveal_focus(page);
    }
    /// Get the control's projected rectangle on either native layout path.
    fn focus_rect(&self, page: &Page<'_>, i: usize) -> Option<[i32; 4]> {
        match self.button_node(page, i) {
            Some(n) if self.is_surface_region(n) => self.visible_bounds(n),
            Some(n) => self.viewport_box(n),
            None => Some(page.controls.buttons.get(i)?.bounds),
        }
    }
    /// Prefer the next aligned row or column, retaining the horizontal time anchor on vertical moves.
    pub(super) fn move_direction(&mut self, page: &Page<'_>, input: Input) -> bool {
        let Some(key) = NavigationKey::from_input(input) else {
            return false;
        };
        let Some(i) = self.focus else {
            if let Some(i) = (0..self.button_count(page)).find(|&i| self.tabbable(page, i)) {
                self.focus_button(page, i);
                return true;
            }
            return false;
        };
        let Some([x, y, w, h]) = self.focus_rect(page, i) else {
            return false;
        };
        let vertical = matches!(key, NavigationKey::Up | NavigationKey::Down);
        let neg = matches!(key, NavigationKey::Left | NavigationKey::Up);
        let (along, cross) = if vertical {
            (
                i64::from(y) * 2 + i64::from(h),
                self.focus_anchor.unwrap_or(i64::from(x) * 2 + i64::from(w)),
            )
        } else {
            (
                i64::from(x) * 2 + i64::from(w),
                i64::from(y) * 2 + i64::from(h),
            )
        };
        let best = (0..self.button_count(page))
            .filter(|&n| n != i && self.tabbable(page, n))
            .filter_map(|n| {
                let [x, y, w, h] = self.focus_rect(page, n)?;
                let (p, q, extent, span) = if vertical { (y, x, h, w) } else { (x, y, w, h) };
                let delta =
                    (2 * i64::from(p) + i64::from(extent) - along) * if neg { -1 } else { 1 };
                if delta <= 0 {
                    return None;
                }
                let start = 2 * i64::from(q);
                let end = start + 2 * i64::from(span);
                let gap = (start - cross).max(cross - end).max(0);
                Some((
                    (
                        cross < start || cross >= end,
                        delta + gap * 2,
                        gap,
                        (start + i64::from(span) - cross).abs(),
                        n,
                    ),
                    n,
                ))
            })
            .min_by_key(|v| v.0);
        if let Some((_, n)) = best {
            self.focus_button(page, n);
            self.focus_anchor = vertical.then_some(cross);
            true
        } else {
            false
        }
    }
}
