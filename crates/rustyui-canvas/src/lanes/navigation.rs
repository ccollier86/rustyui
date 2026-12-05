//! Move keyed focus across lanes and intervals using the host’s anchor policy.
use super::{Across, FocusPolicy, Lanes, State, Viewport};

/// Remote highlight independent of row order or interval length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// Stable application lane key.
    pub lane: u64,
    /// Absolute coordinate retained across vertical moves and data refreshes.
    pub position: i64,
}
/// Remote traversal directions within the lanes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Previous interval on this lane.
    Left,
    /// Next interval on this lane.
    Right,
    /// Previous lane at the retained coordinate.
    Up,
    /// Next lane at the retained coordinate.
    Down,
}
/// Result of navigation for the host's update loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Movement {
    /// The cursor moved and was revealed.
    Moved,
    /// The direction has no eligible destination in the current model and range.
    Boundary,
}
impl State {
    /// Return the currently retained lane and coordinate, even if that lane is temporarily absent.
    pub fn cursor(&self) -> Option<Cursor> {
        self.cursor
    }
    /// Select and reveal a lane/coordinate pair in the current range.
    pub fn focus(&mut self, data: &Lanes, v: Viewport, cursor: Cursor) -> bool {
        let Some(&index) = data.indices.get(&cursor.lane) else {
            return false;
        };
        if !self.window.contains(&cursor.position) {
            return false;
        }
        self.cursor = Some(cursor);
        self.pan_remainder = 0;
        let bottom = (index as i128 + 1) * i128::from(v.row);
        let min_top = (bottom - i128::from(v.body_height())).max(0);
        let row_top = bottom - i128::from(v.row);
        self.top = i128::from(self.top)
            .clamp(min_top.min(row_top), row_top)
            .min(i128::from(v.max_y(data.rows.len()))) as i64;
        let position = i128::from(cursor.position);
        self.left = self.clamp_left(
            i128::from(self.left).clamp(position - i128::from(self.visible_span()) + 1, position),
        );
        true
    }
    /// Move across adjacent intervals or lanes, applying the configured anchoring policy.
    pub fn navigate(
        &mut self,
        data: &Lanes,
        v: Viewport,
        direction: Direction,
        policy: FocusPolicy,
    ) -> Movement {
        let Some(current) = self.cursor else {
            let Some(row) = data.rows.first() else {
                return Movement::Boundary;
            };
            let position = match policy.across {
                Across::KeepPosition => self.left,
                Across::NearestInterval => {
                    let Some(interval) = row.nearest(self.left, self.window.clone()) else {
                        return Movement::Boundary;
                    };
                    policy.anchor.position(interval, &self.window)
                }
            };
            self.focus(
                data,
                v,
                Cursor {
                    lane: row.id,
                    position,
                },
            );
            return Movement::Moved;
        };
        let Some(&index) = data.indices.get(&current.lane) else {
            return Movement::Boundary;
        };
        let next = match direction {
            Direction::Up | Direction::Down => {
                let i = if direction == Direction::Up {
                    index.checked_sub(1)
                } else {
                    index.checked_add(1)
                };
                let Some(row) = i.and_then(|i| data.rows.get(i)) else {
                    return Movement::Boundary;
                };
                let position = match policy.across {
                    Across::KeepPosition => current.position,
                    Across::NearestInterval => {
                        let Some(interval) = row.nearest(current.position, self.window.clone())
                        else {
                            return Movement::Boundary;
                        };
                        policy.anchor.position(interval, &self.window)
                    }
                };
                Cursor {
                    lane: row.id,
                    position,
                }
            }
            Direction::Left | Direction::Right => {
                let list = &data.rows[index].intervals;
                let item = if direction == Direction::Left {
                    let i = list.partition_point(|p| p.end <= current.position);
                    i.checked_sub(1).and_then(|i| list.get(i))
                } else {
                    list.get(list.partition_point(|p| p.start <= current.position))
                };
                let Some(p) =
                    item.filter(|p| p.end > self.window.start && p.start < self.window.end)
                else {
                    return Movement::Boundary;
                };
                let position = policy.anchor.position(p, &self.window);
                Cursor {
                    position,
                    ..current
                }
            }
        };
        self.focus(data, v, next);
        Movement::Moved
    }
}
