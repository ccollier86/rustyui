//! Deliver native events, scheduled ticks and typed view activations to Rust app models.
use crate::Event;
/// An input notification delivered to application logic on the window thread.
pub enum AppEvent<'a> {
    /// The model's requested frame deadline has arrived.
    Tick(std::time::Instant),
    /// A platform event, including dropped files and host wakeups.
    Platform(&'a Event),
    /// A button activation to map through the generated view's action function.
    Button(usize),
    /// An action originating in a row, identified by authored control and application key.
    RowButton(usize, u64),
    /// A range control proposed a new stepped value.
    Value(usize, i32),
}

impl AppEvent<'_> {
    /// Map a form edit to the current view's generated typed change enum.
    pub fn change<C>(&self, lookup: impl FnOnce(usize, i32) -> Option<C>) -> Option<C> {
        match self {
            Self::Value(index, value) => lookup(*index, *value),
            _ => None,
        }
    }
    /// Map a button activation to the current generated view's typed action.
    pub fn action<A, T: TryFrom<rustyui_canvas::Activation>>(
        &self,
        lookup: impl FnOnce(T) -> Option<A>,
    ) -> Option<A> {
        let (control, key) = match *self {
            Self::Button(i) => (i, None),
            Self::RowButton(i, key) => (i, Some(key)),
            _ => return None,
        };
        rustyui_canvas::Activation { control, key }.action(lookup)
    }
}
