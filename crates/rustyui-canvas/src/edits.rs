//! Carry model proposals from native controls.

/// A user edit before the page maps it to the application's typed change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    /// A slider proposed a stepped integer.
    Range {
        /// Authored control index.
        control: usize,
        /// Proposed value.
        value: i32,
    },
    /// A user opened or dismissed this overlay.
    Open {
        /// Compiled panel ID.
        panel: &'static str,
        /// Proposed visible state.
        open: bool,
    },
}
