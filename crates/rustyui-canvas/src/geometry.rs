//! Carry native document rectangles and their reachable root scroll offsets through a single layout pass.
use std::ops::RangeInclusive;

/// Layout shared by rendering, hit testing and keyboard focus.
pub struct PageGeometry {
    /// Border boxes in document order and unscrolled logical pixels.
    pub boxes: Vec<[i32; 4]>,
    /// Reachable vertical offsets for the root, including zero.
    pub scroll_y: RangeInclusive<i32>,
}

impl From<Vec<[i32; 4]>> for PageGeometry {
    /// Wrap an existing custom layout that has no scrollable root.
    fn from(boxes: Vec<[i32; 4]>) -> Self {
        Self {
            boxes,
            scroll_y: 0..=0,
        }
    }
}
