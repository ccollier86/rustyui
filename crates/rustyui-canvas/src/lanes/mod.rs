//! Project keyed intervals in parallel lanes into a clipped host slot shared by painting, input and navigation.
mod axis;
mod decoration;
mod focus_policy;
mod frame;
mod model;
mod navigation;
mod state;
mod viewport;

pub use decoration::{Decorations, Marker, MarkerInput, Ticks};
pub use focus_policy::{Across, Anchor, FocusPolicy};
pub use frame::{Frame, Hit, Item, Region};
pub use model::{Interval, Lane, Lanes};
pub use navigation::{Cursor, Direction, Movement};
pub use state::State;
pub use viewport::{Metrics, Viewport};
