//! Configure keyboard focus independently of the units, labels and actions in the host model.
use super::{Interval, Lane};
use std::ops::Range;

/// How a vertical step chooses a coordinate in the adjacent lane.
#[derive(Debug, Default, Clone, Copy)]
pub enum Across {
    /// Keep the exact coordinate even in an empty lane.
    #[default]
    KeepPosition,
    /// Select the nearest interval in the adjacent lane; an empty lane is a boundary.
    NearestInterval,
}
/// Where to place focus inside a selected interval clipped to the current range.
#[derive(Debug, Default, Clone, Copy)]
pub enum Anchor {
    /// Select the first included unit.
    Start,
    /// Select the midpoint, rounded toward the start.
    #[default]
    Center,
}
/// Options for adjacent-interval and cross-lane navigation.
#[derive(Debug, Default, Clone, Copy)]
pub struct FocusPolicy {
    /// How to resolve vertical moves.
    pub across: Across,
    /// Coordinate to use when navigation chooses a specific interval.
    pub anchor: Anchor,
}
impl Anchor {
    /// Choose a coordinate inside the visible domain of a known intersecting interval.
    pub(super) fn position(self, interval: &Interval, range: &Range<i64>) -> i64 {
        let start = interval.start.max(range.start);
        match self {
            Self::Start => start,
            Self::Center => {
                let length = i128::from(interval.end.min(range.end)) - i128::from(start);
                (i128::from(start) + length / 2) as i64
            }
        }
    }
}
impl Lane {
    /// Find the closest included unit on either side, preferring the earlier interval on a tie.
    pub(super) fn nearest(&self, at: i64, range: Range<i64>) -> Option<&Interval> {
        let pivot = self.intervals.partition_point(|i| i.end <= at);
        let earlier = pivot.checked_sub(1).and_then(|n| self.intervals.get(n));
        let later = self.intervals.get(pivot);
        [earlier, later]
            .into_iter()
            .flatten()
            .filter(|i| i.start < range.end && i.end > range.start)
            .min_by_key(|i| at.abs_diff(at.clamp(i.start, i.end - 1)))
    }
}
