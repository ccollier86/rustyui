//! Describe the inline space available to the host when measuring intrinsic text content.
/// The width constraint from the native layout algorithm, in logical pixels.
#[derive(Clone, Copy, Debug)]
pub enum TextWidth {
    /// Measure the natural single-line advance.
    MaxContent,
    /// Measure the narrowest content width at the supported line-break opportunities.
    MinContent,
    /// Fit inside an available content-box width.
    AtMost(f32),
}

impl TextWidth {
    /// Reserve enough whole paint pixels for an intrinsic single line while respecting a narrower available width.
    pub(crate) fn single_line_extent(self, measured: f32) -> f32 {
        match self {
            Self::AtMost(limit) => measured.ceil().min(limit.max(0.0)),
            Self::MinContent | Self::MaxContent => measured.ceil(),
        }
    }
}
