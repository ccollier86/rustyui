//! Paint uniform solid control strokes in logical pixels using the host's existing rectangle operations.
use crate::Painter;

/// Paint the band between two concentric rounded rectangles. The offset locates its inner edge relative to the border box.
pub fn paint_stroke(
    p: &mut impl Painter,
    [x, y, w, h]: [i32; 4],
    radius: u16,
    width: u16,
    offset: i32,
    rgba: u32,
) -> Result<(), String> {
    if width == 0 || rgba as u8 == 0 || w <= 0 || h <= 0 {
        return Ok(());
    }
    let width = i64::from(width);
    let growth = i64::from(offset) + width;
    let (x, y) = (i64::from(x) - growth, i64::from(y) - growth);
    let (outer_w, outer_h) = (i64::from(w) + 2 * growth, i64::from(h) + 2 * growth);
    if outer_w <= 0 || outer_h <= 0 {
        return Ok(());
    }
    let base = i64::from(radius).min(i64::from(w.min(h)) / 2);
    let outer_r = if base == 0 {
        0
    } else {
        (base + growth).clamp(0, outer_w.min(outer_h) / 2)
    };
    let inner_r = (outer_r - width).max(0);
    let span = |p: &mut _, left, top, sw, sh| strip(p, [x + left, y + top, sw, sh], rgba);
    if outer_r == 0 {
        if outer_w <= 2 * width || outer_h <= 2 * width {
            return span(p, 0, 0, outer_w, outer_h);
        }
        span(p, 0, 0, outer_w, width)?;
        span(p, 0, outer_h - width, outer_w, width)?;
        span(p, 0, width, width, outer_h - 2 * width)?;
        return span(p, outer_w - width, width, width, outer_h - 2 * width);
    }
    let cap = outer_r.max(width).min(outer_h / 2);
    // Each cap scanline has at most two disjoint spans, including for translucent colors.
    for row in 0..cap {
        let left = inset(outer_r, row);
        let hole = if row < width || outer_w <= 2 * width {
            None
        } else {
            Some(width + inset(inner_r, row - width))
        };
        for top in [row, outer_h - 1 - row] {
            if let Some(inner) = hole {
                span(p, left, top, inner - left, 1)?;
                span(p, outer_w - inner, top, inner - left, 1)?;
            } else {
                span(p, left, top, outer_w - 2 * left, 1)?;
            }
        }
    }
    let middle = outer_h - 2 * cap;
    if middle > 0 {
        if outer_w <= 2 * width || outer_h <= 2 * width {
            span(p, 0, cap, outer_w, middle)?;
        } else {
            span(p, 0, cap, width, middle)?;
            span(p, outer_w - width, cap, width, middle)?;
        }
    }
    Ok(())
}
/// Compute the horizontal inset of a circular corner at a pixel's vertical center.
fn inset(radius: i64, row: i64) -> i64 {
    if row >= radius {
        return 0;
    }
    let r = radius as f64;
    let d = r - row as f64 - 0.5;
    (r - (r * r - d * d).sqrt()).round() as i64
}
/// Submit one nonempty band, keeping extreme coordinates representable in native logical pixels.
fn strip(p: &mut impl Painter, [x, y, w, h]: [i64; 4], rgba: u32) -> Result<(), String> {
    let bound = |v: i64| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX));
    let (right, bottom) = (bound(x + w), bound(y + h));
    let (x, y) = (bound(x), bound(y));
    let (w, h) = (
        (right - x).min(i64::from(i32::MAX)),
        (bottom - y).min(i64::from(i32::MAX)),
    );
    if w <= 0 || h <= 0 {
        return Ok(());
    }
    if rgba as u8 == 255 {
        p.rect(x as i32, y as i32, w as u32, h as u32, rgba >> 8)
    } else {
        p.panel([x as i32, y as i32, w as i32, h as i32], 0, rgba)
    }
}
