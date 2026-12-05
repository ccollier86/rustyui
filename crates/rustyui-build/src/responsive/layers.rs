//! Emit the shared native layer interface for static and model-driven responsive page props.
use std::fmt::Write;

/// Connect a page's existing layout and paint operations to the native layer compositor.
pub(super) fn emit(
    nodes: &[super::BoxDef],
    out: &mut String,
    bounds: &str,
    props: &str,
    prepare: &str,
    draw: &str,
) {
    let fallback = nodes
        .iter()
        .filter_map(|b| b.control.as_ref())
        .position(|c| c.fallback);
    let measure = if nodes.iter().any(|n| n.measures_text) {
        "/// Reconcile the model and measure native text before focus is resolved.\nfn prepare_with_painter(&self,state:&mut rustyui_canvas::Interaction,p:&mut impl rustyui_canvas::Painter)->Result<(),String>{prepare_layout(p,state,self)}"
    } else {
        ""
    };
    writeln!(out, "impl<{bounds}> rustyui_canvas::LayerView for {props} {{
    /// Identify the authored page for hit testing and retained layer state.
    fn page(&self)->&'static rustyui_canvas::Page<'static>{{&PAGE}}
    /// Authored return destination when the invoking control and selected item are unavailable.
    fn fallback_control(&self)->Option<usize>{{{fallback:?}}}
    /// Reconcile the current model before focus transfer.
    fn prepare(&self,state:&mut rustyui_canvas::Interaction)->Result<(),String>{{{prepare}}}
    {measure}
    /// Paint this prepared page on the existing host surface.
    fn draw(&self,state:&mut rustyui_canvas::Interaction,p:&mut impl rustyui_canvas::Painter)->Result<(),String>{{{draw}}}
}}").unwrap();
}
