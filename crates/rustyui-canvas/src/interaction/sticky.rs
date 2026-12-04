//! Project top-sticky boxes and their descendants into the same coordinate system as input and painting.
use super::Interaction;

#[derive(Default)]
pub(crate) struct StickyLayout {
    pub owners: Vec<usize>,
    pub entries: Vec<Sticky>,
}

pub(crate) struct Sticky {
    pub node: usize,
    pub parent: usize,
    pub inset: i32,
    pub bottom_gap: i32,
    pub shift: i32,
}

impl StickyLayout {
    /// Read the combined shift from a box and any sticky ancestors, using zero for ordinary flow.
    pub fn shift(&self, node: usize) -> i32 {
        self.owners
            .get(node)
            .and_then(|id| id.checked_sub(1))
            .map_or(0, |i| self.entries[i].shift)
    }
}

impl Interaction {
    /// Update only sticky boxes after installing new layout or moving a scrollport, outermost first.
    pub(super) fn position_sticky(&mut self) {
        for i in 0..self.sticky.entries.len() {
            let entry = &self.sticky.entries[i];
            let node = entry.node;
            let parent = entry.parent;
            let inherited = self.sticky.shift(parent);
            let pane = self.panes.owner(node);
            let port = if pane == 0 {
                0
            } else {
                self.viewport_box(self.panes.node(pane)).unwrap()[1]
            };
            let [_, natural, _, height] = self.scrolled_box(node).unwrap();
            let [_, parent_y, _, parent_h] = self.scrolled_box(parent).unwrap();
            let parent_is_port = if pane == 0 {
                parent == 0
            } else {
                parent == self.panes.node(pane)
            };
            let content_bottom = if parent_is_port {
                parent_y
                    .saturating_add(parent_h)
                    .saturating_add(self.scroll_for(pane).max - self.scroll_for(pane).pixels())
            } else {
                parent_y.saturating_add(parent_h)
            };
            let limit = content_bottom
                .saturating_sub(entry.bottom_gap)
                .saturating_sub(height)
                .saturating_sub(natural);
            let target = port
                .saturating_add(entry.inset)
                .saturating_sub(natural.saturating_add(inherited));
            self.sticky.entries[i].shift = inherited.saturating_add(target.min(limit).max(0));
        }
    }
}
