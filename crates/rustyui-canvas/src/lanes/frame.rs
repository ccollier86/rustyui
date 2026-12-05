//! Emit visible interval geometry in paint order and hit-test those exact clipped regions.
use super::{axis::Axis, Cursor, Decorations, Lanes, MarkerInput, State, Ticks, Viewport};

/// Visual role of a projected rectangle. Markers may capture pointer input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// Ruler bin beginning at the supplied absolute coordinate.
    Tick(i64),
    /// Pinned label for the supplied lane.
    Lane(u64),
    /// Visible keyed interval in a lane.
    Interval {
        /// Stable lane key.
        lane: u64,
        /// Stable interval key scoped to its lane.
        interval: u64,
    },
    /// Keyed overlay painted above cells.
    Marker(u64),
}
/// One drawable region after intersection with its track and all enclosing clips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    /// What to render using application labels, textures and theme.
    pub item: Item,
    /// Half-open logical window rectangle [x, y, width, height].
    pub rect: [i32; 4],
}
/// A pointer target obtained from visible painted geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    /// An overlay marker configured to capture input.
    Marker(u64),
    /// Row label pinned to the left of the horizontal axis.
    Lane(u64),
    /// A record at the coordinate under the pointer.
    Interval {
        /// Stable row and exact coordinate for subsequent vertical navigation.
        cursor: Cursor,
        /// Source interval key.
        interval: u64,
    },
}
impl Hit {
    /// Return stable hit identity across pointer movement within the same projected cell.
    pub fn item(self) -> Item {
        match self {
            Self::Marker(id) => Item::Marker(id),
            Self::Lane(id) => Item::Lane(id),
            Self::Interval { cursor, interval } => Item::Interval {
                lane: cursor.lane,
                interval,
            },
        }
    }
}
/// Reusable, viewport-sized geometry buffer. Reproject after model, decoration, input or layout changes.
#[derive(Default)]
pub struct Frame {
    regions: Vec<Region>,
    marker_hits: Vec<usize>,
    axis: Axis,
    interactive: std::ops::Range<usize>,
}
impl Frame {
    /// Invalidate old hit geometry when the host slot disappears while keeping its reusable allocation.
    pub fn clear(&mut self) {
        self.regions.clear();
        self.marker_hits.clear();
        self.interactive = 0..0;
    }
    /// Borrow the visible geometry in paint order; markers are last.
    pub fn regions(&self) -> &[Region] {
        &self.regions
    }
    /// Hit-test half-open painted boxes using the configured overlay input order.
    pub fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        for &index in self.marker_hits.iter().rev() {
            let r = &self.regions[index];
            let [l, t, w, h] = r.rect;
            if (l..l + w).contains(&x) && (t..t + h).contains(&y) {
                if let Item::Marker(id) = r.item {
                    return Some(Hit::Marker(id));
                }
            }
        }
        let cells = &self.regions[self.interactive.clone()];
        // Visible rows are vertically ordered; their label and cells are horizontally ordered.
        let first = cells.partition_point(|r| r.rect[1] + r.rect[3] <= y);
        let last = cells.partition_point(|r| r.rect[1] <= y);
        let row = &cells[first..last];
        let r = row.get(row.partition_point(|r| r.rect[0] + r.rect[2] <= x))?;
        if x < r.rect[0] {
            return None;
        }
        match r.item {
            Item::Lane(id) => Some(Hit::Lane(id)),
            Item::Interval { lane, interval } => Some(Hit::Interval {
                cursor: Cursor {
                    lane,
                    position: (self.axis.boundary(x + 1) - 1) as i64,
                },
                interval,
            }),
            _ => None,
        }
    }
    /// Clip once during projection so drawing and hit testing use identical geometry.
    fn push(&mut self, item: Item, left: i128, right: i128, top: i32, bottom: i32) {
        if right > left && bottom > top {
            self.regions.push(Region {
                item,
                rect: [left as i32, top, (right - left) as i32, bottom - top],
            });
        }
    }
    /// Project only the clipped rows and visible coordinate range. Use the supplied tick grid and overlay markers.
    pub fn project(
        &mut self,
        data: &Lanes,
        state: &State,
        v: Viewport,
        decorations: Decorations<'_>,
    ) {
        self.clear();
        let [cx, cy, cw, ch] = v.clip;
        if cw <= 0 || ch <= 0 {
            return;
        }
        let right = i128::from(cx + cw);
        let left = i128::from(cx.max(v.x()));
        let bottom = cy + ch;
        self.axis = Axis {
            left: state.left,
            span: state.visible_span(),
            x: v.x(),
            width: v.axis_width(),
        };
        if right > left && cy < v.y() {
            if let Some(grid) = decorations.ticks {
                self.ruler(grid, state.window.end, left..right, cy..bottom.min(v.y()));
            }
        }
        let interactive_start = self.regions.len();
        let y = cy.max(v.y());
        let offset = state.top.min(v.max_y(data.rows.len()));
        if bottom > y {
            let first = (i128::from(y - v.y()) + i128::from(offset)) / i128::from(v.row);
            // Compare in the wide domain before converting indexes on 32-bit targets.
            let first = first.min(data.rows.len() as i128) as usize;
            for (i, row) in data.rows.iter().enumerate().skip(first) {
                let row_y = i128::from(v.y()) + i as i128 * i128::from(v.row) - i128::from(offset);
                if row_y >= i128::from(bottom) {
                    break;
                }
                let t = row_y.max(i128::from(y)) as i32;
                let b = (row_y + i128::from(v.row)).min(i128::from(bottom)) as i32;
                self.push(Item::Lane(row.id), cx.into(), right.min(v.x().into()), t, b);
                if right > left {
                    self.cells(row, left, right, t, b);
                }
            }
        }
        self.interactive = interactive_start..self.regions.len();
        if right > left {
            for marker in decorations.markers {
                if !state.window.contains(&marker.position) {
                    continue;
                }
                let x = self.axis.pixel(marker.position.into());
                let l = x.max(left);
                let r = (x + i128::from(marker.width)).min(right);
                if r > l {
                    let index = self.regions.len();
                    self.push(Item::Marker(marker.id), l, r, cy, bottom);
                    if marker.input == MarkerInput::Capture {
                        self.marker_hits.push(index);
                    }
                }
            }
        }
    }
    /// Emit grid ticks and skip any additional ticks that quantize to the same pixel.
    fn ruler(
        &mut self,
        grid: Ticks,
        end: i64,
        horizontal: std::ops::Range<i128>,
        vertical: std::ops::Range<i32>,
    ) {
        let (left, right) = (horizontal.start, horizontal.end);
        let (top, bottom) = (vertical.start, vertical.end);
        let step = i128::from(grid.step.get());
        let origin = i128::from(grid.origin);
        let ceil_tick = |time: i128| origin - (-(time - origin)).div_euclid(step) * step;
        let mut at = ceil_tick(self.axis.boundary(left as i32));
        while at < i128::from(end) {
            let x = self.axis.pixel(at);
            if x >= right {
                break;
            }
            self.push(
                Item::Tick(at as i64),
                x,
                self.axis.pixel(at + step).max(x + 1).min(right),
                top,
                bottom,
            );
            at = ceil_tick(self.axis.boundary((x + 1) as i32)).max(at + step);
        }
    }
    /// Seek to the first contributing interval and jump over collapsed subpixel intervals.
    fn cells(&mut self, row: &super::Lane, left: i128, right: i128, top: i32, bottom: i32) {
        let list = &row.intervals;
        let mut i = list.partition_point(|p| self.axis.pixel(p.end.into()) <= left);
        while let Some(p) = list.get(i) {
            let x = self.axis.pixel(p.start.into());
            if x >= right {
                break;
            }
            let end = self.axis.pixel(p.end.into());
            self.push(
                Item::Interval {
                    lane: row.id,
                    interval: p.id,
                },
                x.max(left),
                end.min(right),
                top,
                bottom,
            );
            i += 1;
            if i < list.len() && self.axis.pixel(list[i].end.into()) <= end {
                i += list[i..].partition_point(|next| self.axis.pixel(next.end.into()) <= end);
            }
        }
    }
}
