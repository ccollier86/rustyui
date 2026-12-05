//! Split an authored host slot into its pinned header, lane labels and scrolling interval body.
type Rect = [i32; 4];

/// Pixel measurements shared by the renderer and input adapter.
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    /// Width reserved on the left for lane labels.
    pub label_width: u32,
    /// Height reserved at the top for the axis ruler.
    pub ruler_height: u32,
    /// Uniform lane row height, in logical pixels.
    pub row_height: u32,
}

/// Window-relative slot geometry including the effective ancestor clip.
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub(super) slot: Rect,
    pub(super) clip: Rect,
    pub(super) label: i32,
    pub(super) ruler: i32,
    pub(super) row: i32,
}
impl Viewport {
    /// Derive the projection from the full layout box and its clip. Zero-size slots draw nothing.
    pub fn new(slot: Rect, clip: Rect, metrics: Metrics) -> Result<Self, String> {
        if metrics.row_height == 0 || metrics.row_height > i32::MAX as u32 {
            return Err("row height must fit a positive logical pixel length".into());
        }
        for [x, y, w, h] in [slot, clip] {
            if w < 0 || h < 0 || x.checked_add(w).is_none() || y.checked_add(h).is_none() {
                return Err("lane rectangles require representable nonnegative extents".into());
            }
        }
        Ok(Self {
            slot,
            clip: crate::interaction::intersect(slot, clip),
            label: metrics.label_width.min(slot[2] as u32) as i32,
            ruler: metrics.ruler_height.min(slot[3] as u32) as i32,
            row: metrics.row_height as i32,
        })
    }
    /// Test whether a pointer belongs to the visible host slot before consuming a wheel or drag.
    pub fn contains(self, x: i32, y: i32) -> bool {
        let [l, t, w, h] = self.clip;
        (l..l + w).contains(&x) && (t..t + h).contains(&y)
    }
    /// Use the full layout bounds and enclosing clips delivered by a compiled host surface.
    pub fn from_slot(slot: crate::MediaSlot<'_>, metrics: Metrics) -> Result<Self, String> {
        Self::new(slot.bounds, slot.clip, metrics)
    }
    /// Return the logical width shared by all cells, ticks and the clock marker.
    pub fn axis_width(self) -> i32 {
        self.slot[2] - self.label
    }
    /// Number of pixels available for lane rows below the pinned ruler.
    pub fn body_height(self) -> i32 {
        self.slot[3] - self.ruler
    }
    /// Leftmost coordinate of the horizontal axis.
    pub(super) fn x(self) -> i32 {
        self.slot[0] + self.label
    }
    /// Top coordinate of the scrollable rows.
    pub(super) fn y(self) -> i32 {
        self.slot[1] + self.ruler
    }
    /// Reachable vertical scroll distance for the lanes at this viewport size.
    pub(super) fn max_y(self, rows: usize) -> i64 {
        (rows as i128 * i128::from(self.row) - i128::from(self.body_height()))
            .clamp(0, i128::from(i64::MAX)) as i64
    }
}
