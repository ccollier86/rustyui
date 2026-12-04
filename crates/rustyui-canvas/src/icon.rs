//! Scale build-prepared SVG rectangles directly into the host's existing paint operations.
use crate::Painter;

/// Paint a compiled monochrome icon with shared rounded edges in logical pixel coordinates.
pub fn paint_icon(
    p: &mut impl Painter,
    [x, y, w, h]: [i32; 4],
    size: (u16, u16),
    rects: &[[u16; 4]],
    ink: u32,
) -> Result<(), String> {
    if size.0 == 0 || size.1 == 0 {
        return Err("icon dimensions must be positive".into());
    }
    let scale = |n: u32, space: i32, base: u16| {
        ((i64::from(n) * i64::from(space) + i64::from(base) / 2) / i64::from(base)) as i32
    };
    for &[a, b, c, d] in rects {
        let l = scale(a.into(), w, size.0);
        let t = scale(b.into(), h, size.1);
        let r = scale(u32::from(a) + u32::from(c), w, size.0);
        let bottom = scale(u32::from(b) + u32::from(d), h, size.1);
        if r > l && bottom > t {
            p.rect(x + l, y + t, (r - l) as u32, (bottom - t) as u32, ink)?;
        }
    }
    Ok(())
}
