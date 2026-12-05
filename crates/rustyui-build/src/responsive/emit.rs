//! Emit inspectable Rust for responsive layout, painting, model bindings and keyboard actions.
use super::BoxDef;
use std::{collections::BTreeSet, fmt::Write};

/// Generate one module whose resize function runs native CSS layout algorithms with the actual window dimensions.
pub(super) fn module(nodes: &[BoxDef], title: &str, size: (i32, i32)) -> String {
    let mut out=format!("// Generated responsive Rust layout, hit testing and painting.\n/// Initial window dimensions in logical pixels.\npub const SIZE:(u32,u32)={size:?};\n");
    out.push_str("/// Resolve the compiled constraints at an arbitrary window size.\npub fn reflow(viewport:(u32,u32))->Result<Vec<[i32;4]>,String>{\n    Ok(page_geometry(viewport)?.boxes)\n}\n/// Compute unscrolled rectangles and reachable offsets in a single layout pass.\nfn page_geometry(viewport:(u32,u32))->Result<rustyui_canvas::PageGeometry,String>{\n    rustyui_canvas::layout::resolve_page(viewport,layout_styles())\n}\n/// Build the compiled constraints shared by initial and content-measured layout.\nfn layout_styles()->Vec<(usize,rustyui_canvas::layout::Style)>{\n    use rustyui_canvas::layout::*;\n    vec![\n");
    for n in nodes {
        writeln!(out, "        ({}, {}),", n.parent, n.style).unwrap();
    }
    out.push_str("    ]\n}\n/// Named HTML regions and their shared paint and layout indexes.\npub const REGIONS:&[(&str,usize)]=&[\n");
    for (i, n) in nodes.iter().enumerate() {
        if let Some(id) = &n.name {
            writeln!(out, "    ({id:?},{i}),").unwrap();
        }
    }
    out.push_str("];\n");
    let controls: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| Some((i, n.control.as_ref()?)))
        .collect();
    let indexes: Vec<_> = controls.iter().map(|(i, _)| i).collect();
    out.push_str("/// Control order for input dispatch. Reflow supplies the actual rectangles.\npub static CONTROLS:rustyui_canvas::Controls=rustyui_canvas::Controls{buttons:&[\n");
    for _ in &controls {
        out.push_str("    rustyui_canvas::Button {bounds:[0;4],target:None},\n");
    }
    writeln!(out,"],popovers:&[]}};\n/// Page description for an embedded native host.\npub static PAGE:rustyui_canvas::Page<'static>=rustyui_canvas::Page{{title:{title:?}, size:SIZE, controls:&CONTROLS, modals:&[], behaviors:&[], reflow:Some(page_geometry), button_nodes:&{indexes:?}}};").unwrap();
    if !controls.is_empty() {
        out.push_str("/// Actions declared by HTML controls.\n#[derive(Debug,Copy,Clone,PartialEq,Eq)]\npub enum Action {\n");
        let names: BTreeSet<_> = controls.iter().map(|(_, c)| &c.action).collect();
        for name in names {
            writeln!(out, "    /// Activate {name}.\n    {name},").unwrap();
        }
        out.push_str("}\n/// Translate a native control index to its typed action.\npub fn action(index:usize)->Option<Action>{\n    match index {\n");
        for (i, (_, c)) in controls.iter().enumerate() {
            writeln!(out, "        {i}=>Some(Action::{}),", c.action).unwrap();
        }
        out.push_str("        _=>None,\n    }\n}\n");
    }
    let fields: BTreeSet<_> = nodes.iter().filter_map(|n| n.field.as_ref()).collect();
    let lifetime = if fields.is_empty() { "" } else { "<'a>" };
    let borrow = if fields.is_empty() { "" } else { "<'_>" };
    writeln!(out,"/// Borrowed application values for this page.\n#[derive(Default)]\npub struct Props{lifetime} {{").unwrap();
    for field in fields {
        writeln!(
            out,
            "    /// Current value of {field}.\n    pub {field}: Option<&'a str>,"
        )
        .unwrap();
    }
    out.push_str("}\n");
    if nodes.iter().any(|n| n.measures_text) {
        super::text_layout::emit(&mut out, nodes, &[], "", &format!("Props{borrow}"), false);
        writeln!(out,"/// Prepare content sizes, then paint using the geometry exposed to input.\npub fn paint_with_props(p:&mut impl rustyui_canvas::Painter,state:&mut rustyui_canvas::Interaction,props:&Props{borrow})->Result<(),String>{{prepare_layout(p,state,props)?;draw_prepared(p,state,props)}}").unwrap();
    } else {
        writeln!(out,"/// Paint at the most recently resolved window size.\npub fn paint_with_props(p:&mut impl rustyui_canvas::Painter,state:&rustyui_canvas::Interaction,props:&Props{borrow})->Result<(),String>{{draw_prepared(p,state,props)}}").unwrap();
    }
    writeln!(out,"/// Paint an already prepared page using its published native geometry.\nfn draw_prepared(p:&mut impl rustyui_canvas::Painter,state:&rustyui_canvas::Interaction,props:&Props{borrow})->Result<(),String>{{\n    let _=(props,&p,&state);").unwrap();
    for (i, n) in nodes.iter().enumerate() {
        let value = n.field.as_ref().map_or_else(
            || format!("{:?}", n.fallback()),
            |f| format!("props.{f}.unwrap_or({:?})", n.fallback()),
        );
        let index = controls
            .iter()
            .position(|(j, _)| *j == i)
            .map(|i| i.to_string());
        let node = i.to_string();
        let clip = (i > 0 && nodes[n.parent].clip_children).then_some(node.as_str());
        let drawing = super::paint::node(
            n,
            &super::control_theme::ink(nodes, i, false),
            index.as_deref(),
            &value,
            "false",
            &node,
            super::paint::Clips {
                pane: clip,
                button: super::paint::icon_button(nodes, n, false),
            },
        );
        if !drawing.is_empty() {
            let height = if n.lines.is_some()
                || n.media.is_some()
                || n.icon.is_some()
                || n.background.is_some()
                || n.control.as_ref().is_some_and(|c| {
                    !c.backgrounds.is_empty() || c.theme.border.is_some_and(|b| b.width > 0)
                }) {
                "h"
            } else {
                "_"
            };
            writeln!(
                out,
                "    if let Some([x,y,w,{height}])=state.paint_bounds({i})? {{\n{drawing}    }}"
            )
            .unwrap();
        }
    }
    out.push_str(&super::outline::pass(nodes, false));
    out.push_str("    state.paint_scrollbar(p)\n}\n");
    out.push_str(&crate::accessibility::emit(
        controls.iter().map(|(_, c)| &c.name),
    ));
    super::layers::emit(
        nodes,
        &mut out,
        "",
        &format!("Props{borrow}"),
        "let _=state;Ok(())",
        if nodes.iter().any(|n| n.measures_text) {
            "paint_with_props(p,state,self)"
        } else {
            "draw_prepared(p,state,self)"
        },
    );
    out
}
