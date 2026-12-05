//! Describe immutable build-prepared icon samples for a native painter.
/// Format and borrowed static storage of a rasterized icon's pixels.
#[derive(Debug, Clone, Copy)]
pub enum IconPixels {
    /// One coverage byte per pixel, tinted with the view's resolved text color.
    Alpha(&'static [u8]),
    /// Straight-alpha red, green, blue, alpha bytes in row order.
    Rgba(&'static [u8]),
}

/// One physical resolution of a static icon, in increasing order within its table.
#[derive(Debug)]
pub struct IconRaster {
    /// Physical sample width in pixels.
    pub width: u16,
    /// Physical sample height in pixels.
    pub height: u16,
    /// Tightly packed immutable samples starting at the top left.
    pub pixels: IconPixels,
}
