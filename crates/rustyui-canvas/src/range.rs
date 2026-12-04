//! Map bounded whole-number range values to native pointer, keyboard and paint coordinates.
use crate::Painter;

/// Whole-number bounds and step compiled from an HTML range input.
#[derive(Clone, Copy)]
pub struct Range {
    /// Inclusive lower bound.
    pub min: i32,
    /// Inclusive upper bound.
    pub max: i32,
    /// Positive distance between adjacent values.
    pub step: i32,
    /// Authored value before the app supplies one.
    pub initial: i32,
}
impl Range {
    /// Clamp and snap a model value onto the authored step grid.
    pub fn snap(self, value: i32) -> i32 {
        let min = i64::from(self.min);
        let step = i64::from(self.step.max(1));
        let delta = i64::from(value.clamp(self.min, self.max)) - min;
        (min + ((delta + step / 2) / step) * step).min(i64::from(self.max)) as i32
    }
    /// Convert a pointer coordinate to the nearest legal value, allowing capture past either edge.
    pub(crate) fn at(self, x: i32, bounds: [i32; 4]) -> i32 {
        let t = ((f64::from(x) - f64::from(bounds[0]) - 6.0) / f64::from((bounds[2] - 12).max(1)))
            .clamp(0.0, 1.0);
        let steps = (i64::from(self.max) - i64::from(self.min)) / i64::from(self.step);
        (i64::from(self.min) + (t * steps as f64).round() as i64 * i64::from(self.step)) as i32
    }
    /// Paint the same centered track and rectangular thumb as the browser preview stylesheet.
    pub fn paint(
        self,
        painter: &mut impl Painter,
        bounds: [i32; 4],
        value: i32,
        track: u32,
        thumb: u32,
        focus: bool,
    ) -> Result<(), String> {
        let [x, y, w, h] = bounds;
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let thumb_w = w.min(12);
        let thumb_h = h.min(18);
        let fraction = (f64::from(self.snap(value)) - f64::from(self.min))
            / (f64::from(self.max) - f64::from(self.min));
        let offset = (fraction * f64::from(w - thumb_w)).round() as i32;
        painter.rect(x, y + (h - h.min(4)) / 2, w as u32, h.min(4) as u32, track)?;
        painter.rect(
            x + offset,
            y + (h - thumb_h) / 2,
            thumb_w as u32,
            thumb_h as u32,
            thumb,
        )?;
        if focus {
            painter.rect(x, y, w as u32, 1, thumb)?;
            painter.rect(x, y + h - 1, w as u32, 1, thumb)?;
            painter.rect(x, y, 1, h as u32, thumb)?;
            painter.rect(x + w - 1, y, 1, h as u32, thumb)?;
        }
        Ok(())
    }
}
