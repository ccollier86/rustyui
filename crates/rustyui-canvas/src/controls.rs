//! Store the hit regions emitted by the screen compiler.
/// A compiled toggle button and its logical [left, top, width, height].
pub struct Button {
    /// Hit region in the generated view.
    pub bounds: [i32; 4],
    /// Identifier of the auto popover toggled by this button.
    pub target: Option<&'static str>,
}

/// Bounds of a top-layer panel used for light dismissal.
pub struct Popover {
    /// Identifier referenced by its buttons.
    pub id: &'static str,
    /// Logical hit region.
    pub bounds: [i32; 4],
}

/// Read-only geometry emitted by the screen compiler.
pub struct Controls {
    /// Buttons in document and keyboard order.
    pub buttons: &'static [Button],
    /// Auto popovers available in this view.
    pub popovers: &'static [Popover],
}
