//! Carry unscrolled native boxes, scroll ranges and ancestor ownership through a layout pass.
use std::ops::RangeInclusive;

/// Layout shared by rendering, hit testing and keyboard focus.
pub struct PageGeometry {
    /// Border boxes in document order and unscrolled logical pixels.
    pub boxes: Vec<[i32; 4]>,
    /// Reachable vertical offsets for the root, including zero.
    pub scroll_y: RangeInclusive<i32>,
    /// Reachable horizontal offsets for the root, including zero.
    pub scroll_x: RangeInclusive<i32>,
    pub(crate) sticky: crate::interaction::StickyLayout,
    pub(crate) panes: Vec<PaneGeometry>,
    /// Nearest strictly enclosing pane, stored as its one-based index. Zero denotes the root.
    pub(crate) owners: Vec<usize>,
}

pub(crate) struct PaneGeometry {
    pub node: usize,
    pub identity: (usize, Option<u64>),
    pub axes: [bool; 2],
    pub range_x: RangeInclusive<i32>,
    pub range: RangeInclusive<i32>,
}

impl PageGeometry {
    /// Construct a custom page from document boxes and its reachable root offsets.
    pub fn new(boxes: Vec<[i32; 4]>, scroll_y: RangeInclusive<i32>) -> Self {
        Self {
            boxes,
            scroll_y,
            panes: Vec::new(),
            scroll_x: 0..=0,
            sticky: Default::default(),
            owners: Vec::new(),
        }
    }
}

impl From<Vec<[i32; 4]>> for PageGeometry {
    /// Wrap a custom layout without scrollable panes. Set `scroll_y` to enable root scrolling.
    fn from(boxes: Vec<[i32; 4]>) -> Self {
        Self::new(boxes, 0..=0)
    }
}
