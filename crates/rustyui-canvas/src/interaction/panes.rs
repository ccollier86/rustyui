//! Preserve per-pane offsets and project ancestor clipping into viewport coordinates.
use super::{contains, scroll::ScrollAxis, Interaction};
use crate::{geometry::PaneGeometry, Painter};
use std::collections::HashMap;

#[cfg(feature = "responsive")]
pub(super) type PaneOffsets = HashMap<(usize, Option<u64>), (f64, f64)>;

#[derive(Default)]
pub(super) struct Panes {
    owners: Vec<usize>,
    entries: Vec<(PaneGeometry, ScrollAxis, ScrollAxis)>,
}

impl Panes {
    /// Reattach offsets by authored node and stable row key after reflow or reconciliation.
    pub fn install(&mut self, geometry: Vec<PaneGeometry>, owners: Vec<usize>) {
        let offsets: HashMap<_, _> = self
            .entries
            .drain(..)
            .map(|(g, y, x)| (g.identity, (y.offset, x.offset)))
            .collect();
        self.owners = owners;
        self.entries.extend(geometry.into_iter().map(|g| {
            let (y, x) = offsets.get(&g.identity).copied().unwrap_or_default();
            let mut vertical = ScrollAxis {
                offset: y,
                ..Default::default()
            };
            let mut horizontal = ScrollAxis {
                offset: x,
                ..Default::default()
            };
            vertical.set_range(g.range.clone());
            horizontal.set_range(g.range_x.clone());
            (g, vertical, horizontal)
        }));
    }

    /// Save nonzero offsets by pane identity during the constraint-only phase of a measured reflow.
    #[cfg(feature = "responsive")]
    pub(super) fn saved_offsets(&self) -> PaneOffsets {
        self.entries
            .iter()
            .filter(|(_, y, x)| y.offset != 0. || x.offset != 0.)
            .map(|(g, y, x)| (g.identity, (y.offset, x.offset)))
            .collect()
    }
    /// Reconcile wheel or focus movement that happened after constraint layout and before text measurement.
    #[cfg(feature = "responsive")]
    pub(super) fn reconcile_offsets(&self, saved: &mut PaneOffsets) {
        for (pane, vertical, horizontal) in &self.entries {
            if let Some((y, x)) = saved.get_mut(&pane.identity) {
                *y = vertical.retained_offset(*y);
                *x = horizontal.retained_offset(*x);
            }
        }
    }

    /// Restore offsets that still fit after the host has measured text in the new viewport.
    #[cfg(feature = "responsive")]
    pub(super) fn restore_offsets(&mut self, saved: &PaneOffsets) {
        for (g, y, x) in &mut self.entries {
            if let Some((old_y, old_x)) = saved.get(&g.identity) {
                y.offset = old_y.clamp(f64::from(y.min), f64::from(y.max));
                x.offset = old_x.clamp(f64::from(x.min), f64::from(x.max));
            }
        }
    }

    /// Find the pane whose offset moves a node, with zero representing the page root.
    pub fn owner(&self, node: usize) -> usize {
        self.owners.get(node).copied().unwrap_or(0)
    }

    /// Return the node at the outer edge of a pane.
    pub fn node(&self, pane: usize) -> usize {
        self.entries[pane - 1].0.node
    }
}

impl Interaction {
    /// Read the scroll metrics for a nested pane or the root.
    pub(super) fn scroll_for(&self, pane: usize) -> &ScrollAxis {
        if pane == 0 {
            &self.scroll
        } else {
            &self.panes.entries[pane - 1].1
        }
    }

    /// Mutate the fractional offset for exactly one scrolling container.
    pub(super) fn scroll_for_mut(&mut self, pane: usize) -> &mut ScrollAxis {
        if pane == 0 {
            &mut self.scroll
        } else {
            &mut self.panes.entries[pane - 1].1
        }
    }

    /// Find the innermost enclosing pane configured to move on this axis.
    pub(super) fn axis_owner(&self, mut pane: usize, axis: usize) -> usize {
        while pane != 0 && !self.panes.entries[pane - 1].0.axes[axis] {
            pane = self.panes.owner(self.panes.node(pane));
        }
        pane
    }
    /// Read a pane's horizontal offset.
    pub(super) fn horizontal(&self, pane: usize) -> &ScrollAxis {
        if pane == 0 {
            &self.horizontal
        } else {
            &self.panes.entries[pane - 1].2
        }
    }
    /// Access one pane's horizontal offset for wheel and focus movement.
    pub(super) fn horizontal_mut(&mut self, pane: usize) -> &mut ScrollAxis {
        if pane == 0 {
            &mut self.horizontal
        } else {
            &mut self.panes.entries[pane - 1].2
        }
    }
    /// Project a node's unscrolled box by the rounded offsets of its strictly enclosing panes.
    pub(super) fn scrolled_box(&self, node: usize) -> Option<[i32; 4]> {
        let mut rect = *self.rectangles.get(node)?;
        if node != 0 {
            rect[0] = rect[0].saturating_sub(self.horizontal.pixels());
            rect[1] = rect[1].saturating_sub(self.scroll_y());
            let mut pane = self.panes.owner(node);
            while pane != 0 {
                rect[0] = rect[0].saturating_sub(self.horizontal(pane).pixels());
                rect[1] = rect[1].saturating_sub(self.scroll_for(pane).pixels());
                pane = self.panes.owner(self.panes.node(pane));
            }
        }
        Some(rect)
    }

    /// Project normal-flow geometry and apply the resolved sticky shift to the complete subtree.
    pub(super) fn viewport_box(&self, node: usize) -> Option<[i32; 4]> {
        let mut rect = self.scrolled_box(node)?;
        rect[1] = rect[1].saturating_add(self.sticky.shift(node));
        Some(rect)
    }

    /// Intersect every enclosing scrollport for this node, excluding its own border box.
    pub(super) fn pane_clip(&self, node: usize) -> Option<[i32; 4]> {
        let mut pane = self.panes.owner(node);
        let mut clip = None;
        while pane != 0 {
            let parent = self.panes.node(pane);
            let rect = self.viewport_box(parent)?;
            clip = Some(clip.map_or(rect, |inner| intersect(inner, rect)));
            pane = self.panes.owner(parent);
        }
        clip
    }

    /// Apply ancestor clipping to an already projected node rectangle.
    pub(super) fn clip_box(&self, node: usize, rect: [i32; 4]) -> [i32; 4] {
        self.pane_clip(node)
            .map_or(rect, |clip| intersect(rect, clip))
    }

    /// Return the visible portion of a node after viewport and enclosing pane clipping.
    pub fn visible_bounds(&self, node: usize) -> Option<[i32; 4]> {
        let (w, h) = self.viewport?;
        let rect = intersect(
            self.clipped_box(node)?,
            [
                0,
                0,
                i32::try_from(w).unwrap_or(i32::MAX),
                i32::try_from(h).unwrap_or(i32::MAX),
            ],
        );
        (rect[2] > 0 && rect[3] > 0).then_some(rect)
    }
    /// Share the same clip for visibility, pointer targeting, and wheel dispatch.
    pub(super) fn clipped_box(&self, node: usize) -> Option<[i32; 4]> {
        let rect = self.viewport_box(node)?;
        Some(self.clip_box(node, rect))
    }

    /// Scope a compiled node's paint operations to its scrollable ancestors.
    pub fn with_node_clip<P: Painter>(
        &self,
        node: usize,
        painter: &mut P,
        draw: impl FnOnce(&mut P) -> Result<(), String>,
    ) -> Result<(), String> {
        match self.pane_clip(node) {
            Some(clip) => painter.with_clip(clip, draw),
            None => draw(painter),
        }
    }

    /// Route a wheel at the topmost visible box to its innermost scrollport.
    pub(super) fn wheel_pane(&self) -> usize {
        let Some(at) = self.pointer else { return 0 };
        if self.panes.entries.is_empty() || self.over_scrollbar(at) {
            return 0;
        }
        let Some(hit) = (0..self.rectangles.len()).rev().find(|&node| {
            self.clipped_box(node)
                .is_some_and(|rect| contains(rect, at))
        }) else {
            return 0;
        };
        self.panes
            .entries
            .binary_search_by_key(&hit, |(g, _, _)| g.node)
            .map_or_else(|_| self.panes.owner(hit), |pane| pane + 1)
    }
}

/// Intersect two half-open rectangles while keeping empty intersections empty.
pub(crate) fn intersect([x, y, w, h]: [i32; 4], [cx, cy, cw, ch]: [i32; 4]) -> [i32; 4] {
    let left = x.max(cx);
    let top = y.max(cy);
    [
        left,
        top,
        x.saturating_add(w)
            .min(cx.saturating_add(cw))
            .saturating_sub(left)
            .max(0),
        y.saturating_add(h)
            .min(cy.saturating_add(ch))
            .saturating_sub(top)
            .max(0),
    ]
}
