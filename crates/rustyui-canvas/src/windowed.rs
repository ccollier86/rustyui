//! Calculate the mounted slice and document extent for fixed-height virtual rows.
use std::ops::Range;

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Window {
    pub rows: Range<usize>,
    pub origin: i32,
    pub limit: i32,
}

impl Window {
    /// Clamp the offset after a model change and include two overscan rows at either end.
    pub fn new(
        count: usize,
        height: u16,
        viewport: u32,
        scroll: i32,
        prefix: i32,
    ) -> Result<Self, String> {
        let extent = count
            .checked_mul(usize::from(height))
            .and_then(|n| i32::try_from(n).ok())
            .and_then(|h| h.checked_add(prefix))
            .ok_or("virtual rows exceed the supported pixel extent")?;
        let limit = extent
            .saturating_sub(i32::try_from(viewport).unwrap_or(i32::MAX))
            .max(0);
        let offset = scroll.clamp(0, limit);
        let end_offset =
            (i64::from(offset) + i64::from(viewport) - i64::from(prefix)).max(0) as usize;
        let offset = offset.saturating_sub(prefix).max(0) as usize;
        let step = usize::from(height);
        let start = (offset / step).saturating_sub(2);
        let end = end_offset.div_ceil(step).saturating_add(2).min(count);
        Ok(Self {
            rows: start..end,
            origin: (start * step) as i32,
            limit,
        })
    }
}
