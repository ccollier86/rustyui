//! Generate native repeated-subtree layout and paint loops from typed collection declarations.
use super::{paint, row_actions::actions, row_api::Schema, BoxDef};
use crate::{binding, each::Each};
use std::fmt::Write;

pub(super) struct Group {
    pub decl: Each,
    pub start: usize,
    pub end: usize,
}
/// Generate the model-driven page module with a shared layout plan and direct Rust row field accesses.
pub(super) fn module(
    nodes: &[BoxDef],
    groups: &[Group],
    title: &str,
    size: (i32, i32),
) -> Result<String, (usize, String)> {
    let schema = Schema::infer(nodes, groups)?;
    let mut out=format!("// Generated native Rust layout, keyed events and painting for {title:?}.\n/// Initial logical window dimensions.\npub const SIZE:(u32,u32)={size:?};\n");
    let parents: Vec<_> = nodes.iter().map(|n| n.parent).collect();
    let buttons: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| n.control.as_ref().map(|_| i))
        .collect();
    let ranges: Vec<_> = groups.iter().map(|g| (g.start, g.end)).collect();
    // Before the application supplies rows, only fixed controls have live rectangles.
    let empty_buttons: Vec<_> = buttons
        .iter()
        .map(|i| {
            if nodes[*i].group.is_some() {
                "usize::MAX".to_owned()
            } else {
                let skipped: usize = groups
                    .iter()
                    .take_while(|g| g.end <= *i)
                    .map(|g| g.end - g.start)
                    .sum();
                (i - skipped).to_string()
            }
        })
        .collect();
    let empty_buttons = empty_buttons.join(", ");

    writeln!(out,"/// Source structure of the page's keyed components.\nstatic TEMPLATE:rustyui_canvas::CollectionTemplate=rustyui_canvas::CollectionTemplate{{parents:&{parents:?},repeats:&{ranges:?},buttons:&{buttons:?},reflow:layout_rows}};").unwrap();
    out.push_str("/// Compute native rectangles for the current row occurrences.\nfn layout_rows(size:(u32,u32), nodes:&[rustyui_canvas::InstanceNode])->Result<rustyui_canvas::PageGeometry,String>{\n    use rustyui_canvas::layout::*;\n    let styles=[\n");
    for n in nodes {
        writeln!(out, "        {},", n.style).unwrap();
    }
    out.push_str("    ];\n    resolve_page(size, nodes.iter().map(|n| (n.parent, styles[n.template].clone())).collect())\n}\n");
    writeln!(out,"/// Compute geometry with the default empty collections.\npub fn reflow(size:(u32,u32))->Result<Vec<[i32;4]>,String>{{\n    Ok(TEMPLATE.empty_layout(size)?.boxes)\n}}\n/// Resolve a newly opened page before its model supplies rows.\nfn page_geometry(size:(u32,u32))->Result<rustyui_canvas::PageGeometry,String>{{\n    TEMPLATE.empty_layout(size)\n}}\n/// Button definitions before row expansion.\npub static CONTROLS:rustyui_canvas::Controls=rustyui_canvas::Controls{{buttons:&[").unwrap();
    for _ in &buttons {
        out.push_str("    rustyui_canvas::Button {bounds:[0;4], target:None},\n");
    }
    writeln!(out,"],popovers:&[]}};\n/// Native page descriptor.\npub static PAGE:rustyui_canvas::Page<'static>=rustyui_canvas::Page{{title:{title:?},size:SIZE, controls:&CONTROLS, behaviors:&[], modals:&[], reflow:Some(page_geometry),button_nodes:&[{empty_buttons}]}};").unwrap();
    actions(&mut out, nodes)?;
    schema.props(&mut out);
    let (bounds, types) = schema.generics();
    writeln!(out,"/// Synchronize native layout and input with the current ordered row identities.\npub fn layout_with_props<{bounds}>(state:&mut rustyui_canvas::Interaction,props:&Props<'_,{types}>)->Result<(),String>{{\n    state.set_rows(&PAGE,&TEMPLATE,&[").unwrap();
    for g in groups {
        let field = binding::rust_name(&g.decl.list);
        let key = binding::rust_name(&g.decl.key);
        writeln!(out,"        rustyui_canvas::RowKeys{{name:{:?},len:props.{field}.len(),get:&|i| props.{field}[i].{key}()}},",g.decl.list).unwrap();
    }
    writeln!(out, "    ])\n}}\n/// Draw the current model with native hit regions and geometry in sync.\npub fn paint_with_props<{bounds}>(p:&mut impl rustyui_canvas::Painter,state:&mut rustyui_canvas::Interaction,props:&Props<'_,{types}>)->Result<(),String>{{\n    layout_with_props(state,props)?;").unwrap();
    out.push_str("    for (i, node) in state.instances().iter().enumerate() {\n        let Some([x,y,w,h])=state.paint_bounds(i)? else {continue;};\n        match node.template {\n");
    for (i, n) in nodes.iter().enumerate() {
        let value = match n.field.as_deref() {
            Some(s) if s.contains('.') => {
                let (_, f) = s.split_once('.').unwrap();
                let list = binding::rust_name(&groups[n.group.unwrap()].decl.list);
                format!("props.{list}[node.row].{f}()")
            }
            Some(s) => format!("props.{s}.unwrap_or({:?})", n.label),
            None => format!("{:?}", n.label),
        };
        let drawing = paint::node(
            n,
            n.control
                .as_ref()
                .map(|_| "node.button.expect(\"compiled button\")"),
            &value,
        );
        if !drawing.is_empty() {
            writeln!(out, "            {i}=>{{\n{drawing}            }}").unwrap();
        }
    }
    out.push_str("            _=>(),\n        }\n    }\n    state.paint_scrollbar(p)\n}\n");
    Ok(out)
}
