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
