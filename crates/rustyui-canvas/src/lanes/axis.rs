//! Map half-open millisecond intervals to one integer pixel grid without converting epoch timestamps to floats.
#[derive(Default, Clone, Copy)]
pub(super) struct Axis {
    pub left: i64,
    pub span: i64,
    pub x: i32,
    pub width: i32,
}
impl Axis {
    /// Project an absolute timestamp to its logical left pixel edge.
    pub fn pixel(self, t: i128) -> i128 {
        i128::from(self.x)
            + ((t - i128::from(self.left)) * i128::from(self.width))
                .div_euclid(i128::from(self.span))
    }
    /// Earliest integral timestamp whose projected boundary reaches x; requires a nonempty axis.
    pub fn boundary(self, x: i32) -> i128 {
        let n = (i128::from(x) - i128::from(self.x)) * i128::from(self.span);
        i128::from(self.left) - (-n).div_euclid(i128::from(self.width))
    }
}
