//! Emit the shared native layer interface for static and model-driven responsive page props.
use std::fmt::Write;

/// Connect a page's existing layout and paint operations to the native layer compositor.
pub(super) fn emit(out: &mut String, bounds: &str, props: &str, prepare: &str, draw: &str) {
    writeln!(out, "impl<{bounds}> rustyui_canvas::LayerView for {props} {{
    /// Identify the authored page for hit testing and retained layer state.
    fn page(&self)->&'static rustyui_canvas::Page<'static>{{&PAGE}}
    /// Reconcile the current model before focus transfer.
    fn prepare(&self,state:&mut rustyui_canvas::Interaction)->Result<(),String>{{{prepare}}}
    /// Paint this prepared page on the existing host surface.
    fn draw(&self,state:&mut rustyui_canvas::Interaction,p:&mut impl rustyui_canvas::Painter)->Result<(),String>{{{draw}}}
}}").unwrap();
}
