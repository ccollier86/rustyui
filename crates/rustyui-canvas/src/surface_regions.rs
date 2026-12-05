//! Place the keyed controls of a host surface in its logical coordinate system.
use crate::{collection::Collection, MediaSlot};

/// Compiler-generated reader of a keyed button's optional slot-local [x, y, width, height].
#[doc(hidden)]
pub type RegionReader<'a> = dyn Fn(&crate::InstanceNode) -> Option<[i32; 4]> + 'a;

impl MediaSlot<'_> {
    /// Convert a window rectangle to this slot's local coordinates, retaining its size.
    pub fn local_rect(self, [x, y, w, h]: [i32; 4]) -> [i32; 4] {
        [
            x.saturating_sub(self.bounds[0]),
            y.saturating_sub(self.bounds[1]),
            w,
            h,
        ]
    }
}
impl Collection {
    /// Collect source rectangles once when keyed nodes mount, independent of their current viewport.
    pub(crate) fn bind_regions(&mut self, read: &RegionReader<'_>) {
        self.regions = self
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(i, n)| Some((i, read(n)?)))
            .collect();
    }
    /// Clip an authored region against its surface and place it in unscrolled document coordinates.
    pub(crate) fn region_box(&self, node: usize, local: [i32; 4], boxes: &[[i32; 4]]) -> [i32; 4] {
        if self.nodes[node].hidden {
            return [0; 4];
        }
        let [x, y, w, h] = boxes[self.nodes[node].parent];
        let [l, t, width, height] = crate::interaction::intersect([0, 0, w, h], local);
        [x.saturating_add(l), y.saturating_add(t), width, height]
    }
    /// Restore current regions after native layout or a viewport resize.
    pub(crate) fn place_regions(&self, boxes: &mut [[i32; 4]]) {
        for &(node, local) in &self.regions {
            boxes[node] = self.region_box(node, local, boxes);
        }
    }
    /// Read the bound rectangle before clipping trims the node's hit geometry.
    pub(crate) fn local_region(&self, node: usize) -> Option<[i32; 4]> {
        let index = self
            .regions
            .binary_search_by_key(&node, |entry| entry.0)
            .ok()?;
        Some(self.regions[index].1)
    }
}
