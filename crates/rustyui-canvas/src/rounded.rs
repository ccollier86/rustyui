//! Share the visible logical-pixel spans of a rounded rectangle between native fills, image clips and host hits.
use crate::interaction::intersect;

/// Return the excluded width at each end of this row, sampling the circular corner at its pixel center.
fn inset(height: i32, row: i32, radius: i32) -> i32 {
    let edge = row.min(height - 1 - row);
    if edge >= radius {
        return 0;
    }
    let r = f64::from(radius);
    let d = f64::from(radius - edge) - 0.5;
    (r - (r * r - d * d).sqrt()).round() as i32
}

/// Test a logical pixel against the same half-open bands used for painting.
pub(crate) fn contains(bounds: [i32; 4], radius: u16, clip: [i32; 4], x: i32, y: i32) -> bool {
    let [cx, cy, cw, ch] = intersect(bounds, clip);
    if !(cx..cx.saturating_add(cw)).contains(&x) || !(cy..cy.saturating_add(ch)).contains(&y) {
        return false;
    }
    let [left, top, w, h] = bounds;
    let skip = inset(h, y - top, i32::from(radius).min(w / 2).min(h / 2));
    (skip..w - skip).contains(&(x - left))
}

/// Visit non-overlapping rectangles covering a clipped shape in logical pixels. Equal adjacent spans share one draw.
/// The radius is clamped to half the smaller dimension. A rectangular interior costs a single band.
pub fn visit_bands<E>(
    bounds: [i32; 4],
    radius: u16,
    clip: [i32; 4],
    mut draw: impl FnMut([i32; 4]) -> Result<(), E>,
) -> Result<(), E> {
    let [cx, cy, cw, ch] = intersect(bounds, clip);
    if cw <= 0 || ch <= 0 {
        return Ok(());
    }
    let [x, y, w, h] = bounds;
    let r = i32::from(radius).min(w / 2).min(h / 2);
    let mut row = cy - y;
    let end = row + ch;
    let mut band: Option<[i32; 4]> = None;
    while row < end {
        let skip = inset(h, row, r);
        let left = cx.max(x.saturating_add(skip));
        let right = cx.saturating_add(cw).min(x.saturating_add(w - skip));
        let rows = if row >= r && row < h - r {
            (h - r).min(end) - row
        } else {
            1
        };
        if left < right {
            match &mut band {
                Some([bx, _, bw, bh]) if *bx == left && *bw == right - left => *bh += rows,
                _ => {
                    if let Some(previous) = band.take() {
                        draw(previous)?;
                    }
                    band = Some([left, y + row, right - left, rows]);
                }
            }
        }
        row += rows;
    }
    if let Some(last) = band {
        draw(last)?;
    }
    Ok(())
}
