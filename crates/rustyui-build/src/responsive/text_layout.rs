//! Emit content-sized text readers only for responsive pages whose layout depends on native font metrics.
use super::{
    rows::{expression, Group},
    BoxDef,
};
use std::fmt::Write;

/// Generate preparation with the same borrowed content as paint and reuse the view's ordinary Taffy constraints.
pub(super) fn emit(
    out: &mut String,
    nodes: &[BoxDef],
    groups: &[Group],
    bounds: &str,
    props: &str,
    mounted: bool,
) {
    writeln!(out,"/// Resolve content-dependent geometry with the current host font before querying or dispatching hits.\npub fn prepare_layout<{bounds}>(p:&mut impl rustyui_canvas::Painter,state:&mut rustyui_canvas::Interaction,props:&{props})->Result<(),String>{{").unwrap();
    if mounted {
        out.push_str("layout_with_props(state,props)?;\n");
    }
    out.push_str("measure_layout(p,state,props)\n}\n");
    writeln!(out,"/// Measure and commit text sizes for the already prepared model.\nfn measure_layout<{bounds}>(p:&mut impl rustyui_canvas::Painter,state:&mut rustyui_canvas::Interaction,props:&{props})->Result<(),String>{{let _=props;").unwrap();
    if mounted {
        out.push_str(&super::hierarchy::measure_rows(nodes, groups));
        out.push_str(
            "state.measure_text_layout(&PAGE,p,|_,live|{let node=live?;match node.template {\n",
        );
    } else {
        out.push_str("state.measure_text_layout(&PAGE,p,|i,_|{match i {\n");
    }
    for (i, n) in nodes.iter().enumerate().filter(|(_, n)| n.measures_text) {
        let fallback = format!("{:?}", n.fallback());
        let value = n
            .field
            .as_ref()
            .map_or_else(|| fallback.clone(), |f| expression(n, groups, f, &fallback));
        let face = if n.bold { "Bold" } else { "Sans" };
        writeln!(out,"{i}=>Some(rustyui_canvas::TextLeaf{{text:{value},face:rustyui_canvas::Face::{face},size:{},lines:{}}}),",n.size,n.lines.unwrap_or(1)).unwrap();
    }
    let styles = if mounted {
        "layout_styles"
    } else {
        "|_|layout_styles()"
    };
    writeln!(out, "_=>None,}}}},{styles})\n}}").unwrap();
}
