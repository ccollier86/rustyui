//! Validate and index a lane model once so each frame visits only visible intervals.
use std::collections::{HashMap, HashSet};

/// A stable interval key and a half-open interval in the application's integer coordinate system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    /// Unique within the lane.
    pub id: u64,
    /// Inclusive start coordinate.
    pub start: i64,
    /// Exclusive end coordinate.
    pub end: i64,
}

/// A stable row and its ordered, non-overlapping intervals. Labels and assets stay in the host.
#[derive(Debug)]
pub struct Lane {
    /// Unique row identity across filtering, reordering and paging.
    pub id: u64,
    /// Intervals sorted by starting coordinate. Empty lanes are supported.
    pub intervals: Vec<Interval>,
}

/// An immutable, validated lane model. Replace it when applying a data revision.
#[derive(Debug)]
pub struct Lanes {
    pub(super) rows: Vec<Lane>,
    pub(super) indices: HashMap<u64, usize>,
}
impl Lanes {
    /// Take ownership of ordered geometry records and reject duplicate keys, overlaps or empty intervals.
    pub fn new(rows: Vec<Lane>) -> Result<Self, String> {
        let mut indices = HashMap::with_capacity(rows.len());
        let mut keys = HashSet::new();
        for (i, row) in rows.iter().enumerate() {
            if indices.insert(row.id, i).is_some() {
                return Err(format!("duplicate lane {}", row.id));
            }
            keys.clear();
            let mut previous = None;
            for item in &row.intervals {
                if item.end <= item.start || previous.is_some_and(|end| end > item.start) {
                    return Err(format!(
                        "lane {} interval {} needs an ordered, non-overlapping positive interval",
                        row.id, item.id
                    ));
                }
                if !keys.insert(item.id) {
                    return Err(format!("duplicate interval {} in lane {}", item.id, row.id));
                }
                previous = Some(item.end);
            }
        }
        Ok(Self { rows, indices })
    }
    /// Read the source row by stable lane key.
    pub fn lane(&self, id: u64) -> Option<&Lane> {
        self.indices.get(&id).map(|&i| &self.rows[i])
    }
    /// Find the interval containing a coordinate. Unmodelled gaps return None.
    pub fn at(&self, lane: u64, position: i64) -> Option<&Interval> {
        let list = &self.lane(lane)?.intervals;
        list.get(list.partition_point(|p| p.end <= position))
            .filter(|p| p.start <= position)
    }
}
