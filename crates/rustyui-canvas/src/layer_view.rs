//! Describe the layout and paint phases of a compiled responsive page used in a native layer.
use crate::{Interaction, Page, Painter};

/// Implemented by each responsive page's generated Props. The host retains its window and media.
pub trait LayerView {
    /// Identify the compiled page independently of a frame's borrowed model.
    fn page(&self) -> &'static Page<'static>;
    /// Identify the optional authored toolbar fallback when the invoking record and selection are gone.
    fn fallback_control(&self) -> Option<usize> {
        None
    }
    /// Reconcile this frame's borrowed records, selection and availability before focus is resolved.
    fn prepare(&self, state: &mut Interaction) -> Result<(), String>;
    /// Paint the prepared model in the current viewport using the caller's painter.
    fn draw(&self, state: &mut Interaction, painter: &mut impl Painter) -> Result<(), String>;
}
