//! Describe optional ruler ticks and keyed overlay markers in the same units as the intervals.
use std::num::NonZeroU64;

/// Regular tick coordinates on the pinned header.
#[derive(Debug, Clone, Copy)]
pub struct Ticks {
    /// The coordinate to which the grid is anchored, including after a pan.
    pub origin: i64,
    /// Positive distance between ticks in application units.
    pub step: NonZeroU64,
}
impl Ticks {
    /// Build a grid anchored at origin, rejecting a zero step.
    pub fn new(origin: i64, step: u64) -> Result<Self, String> {
        let step = NonZeroU64::new(step).ok_or_else(|| "tick step must be positive".to_owned())?;
        Ok(Self { origin, step })
    }
}
/// How a marker interacts with pointer input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerInput {
    /// A hit resolves to the cell beneath the marker.
    PassThrough,
    /// A hit resolves to the marker key.
    Capture,
}
/// A keyed vertical indicator across the visible axis, painted in slice order.
#[derive(Debug, Clone, Copy)]
pub struct Marker {
    /// Application identity returned for an interactive marker.
    pub id: u64,
    /// Leading edge in axis units.
    pub position: i64,
    /// Width in logical pixels; zero hides the marker.
    pub width: u32,
    /// Pointer behavior for its visible rectangle.
    pub input: MarkerInput,
}
/// Optional decorations supplied per projection. Defaults to an undecorated viewport.
#[derive(Debug, Default, Clone, Copy)]
pub struct Decorations<'a> {
    /// Grid for the pinned ruler.
    pub ticks: Option<Ticks>,
    /// Overlay only the markers relevant to this view; later markers paint on top.
    pub markers: &'a [Marker],
}
