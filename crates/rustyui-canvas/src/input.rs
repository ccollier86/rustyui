//! Represent pointer and keyboard input in logical page coordinates.
/// Host events accepted by a compiled screen.
#[derive(Clone, Copy, Debug)]
pub enum Input {
    /// Move the primary pointer in logical coordinates.
    Move(i32, i32),
    /// Press the primary pointer.
    Down(i32, i32),
    /// Release the primary pointer.
    Up(i32, i32),
    /// Pointer left the window.
    Leave,
    /// The window lost input focus.
    Blur,
    /// Scroll at the last pointer location, falling back to the root. Positive pixels move toward later content.
    Scroll(f32),
    /// Deliver a wheel event with its current logical pointer location.
    ScrollAt {
        /// Pointer x coordinate.
        x: i32,
        /// Pointer y coordinate.
        y: i32,
        /// Vertical distance in logical pixels.
        pixels: f32,
    },
    /// Two-axis wheel input at a logical pointer location.
    PanAt {
        /// Pointer x.
        x: i32,
        /// Pointer y.
        y: i32,
        /// Horizontal scroll distance.
        dx: f32,
        /// Vertical scroll distance.
        dy: f32,
    },
    /// Scroll one viewport toward the beginning of the page.
    PageUp,
    /// Scroll one viewport toward the end of the page.
    PageDown,
    /// Advance focus, backwards when true.
    Tab(bool),
    /// Activate the focused button on key down.
    Enter,
    /// Arm the focused button on Space down.
    SpaceDown,
    /// Activate the armed button on Space up.
    SpaceUp,
    /// Move within the focused horizontal tab group (left when true).
    Arrow(bool),
    /// Adjust the focused range up (true) or down (false).
    Vertical(bool),
    /// Select the first or last tab in the focused group.
    TabEdge(bool),
    /// Dismiss the current popover or modal.
    Escape,
}
