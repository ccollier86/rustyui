//! Offer remote direction and Back to the app before applying default UI behavior.
use rustyui_canvas::{Activation, NavigationKey};
use std::cell::Cell;

/// A synchronous command for the active page, carrying the stable identity that had focus.
pub struct Navigation<'a> {
    /// Direction or Back reported by the native host.
    pub key: NavigationKey,
    /// Focus before applying this command.
    pub focused: Option<Activation>,
    /// Full record path for a focused child in a nested collection.
    pub row_path: Option<&'a [u64]>,
    pub(crate) handled: &'a Cell<bool>,
}
impl Navigation<'_> {
    /// Claim this input so the host skips its default traversal or dismissal.
    pub fn consume(&self) {
        self.handled.set(true);
    }
    /// Read the focused control as the page's generated action without activating it.
    pub fn focused_action<A, T: TryFrom<Activation>>(
        &self,
        lookup: impl FnOnce(T) -> Option<A>,
    ) -> Option<A> {
        self.focused?.action(lookup)
    }
}
