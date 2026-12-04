//! Deliver native events, scheduled ticks and typed view activations to Rust app models.
use crate::Event;
/// An input notification delivered to application logic on the window thread.
pub enum AppEvent<'a> {
    /// A direction or Back on a page with remote traversal enabled. Consume it to override the default.
    Navigate(crate::Navigation<'a>),
    /// The model's requested frame deadline has arrived.
    Tick(std::time::Instant),
    /// A platform event, including dropped files and host wakeups.
    Platform(&'a Event),
    /// A button activation to map through the generated view's action function.
    Button(usize),
    /// An action originating in a row, identified by authored control and application key.
    RowButton(usize, u64),
    /// A nested row activation with outermost-to-innermost application keys.
    NestedButton(usize, Vec<u64>),
    /// A range control proposed a new stepped value.
    Value(usize, i32),
    /// A text field proposed committed UTF-8 input.
    Text(usize, &'a str),
    /// A user opened or dismissed a native overlay.
    Overlay(&'static str, bool),
}

impl AppEvent<'_> {
    /// Read the owning row keys in outer-to-inner order for a flat or nested action.
    pub fn row_path(&self) -> &[u64] {
        match self {
            Self::RowButton(_, key) => std::slice::from_ref(key),
            Self::NestedButton(_, keys) => keys,
            _ => &[],
        }
    }
    /// Decode any user-proposed field change through the active page's generated edit function.
    pub fn edit<C>(&self, lookup: impl FnOnce(rustyui_canvas::Edit) -> Option<C>) -> Option<C> {
        use rustyui_canvas::Edit;
        match *self {
            Self::Text(control, value) => lookup(Edit::Text { control, value }),
            Self::Value(control, value) => lookup(Edit::Range { control, value }),
            Self::Overlay(panel, open) => lookup(Edit::Open { panel, open }),
            _ => None,
        }
    }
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
            Self::NestedButton(i, ref keys) => (i, Some(*keys.last()?)),
            Self::RowButton(i, key) => (i, Some(key)),
            _ => return None,
        };
        rustyui_canvas::Activation { control, key }.action(lookup)
    }
}
