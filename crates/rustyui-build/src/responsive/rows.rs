//! Generate native repeated-subtree layout and paint loops from typed collection declarations.
use super::{paint, row_actions::actions, row_api::Schema, BoxDef};
use crate::{binding, each::Each};
use std::fmt::Write;

pub(super) struct Group {
    pub decl: Each,
    pub name: String,
    pub parent: Option<usize>,
    pub member: String,
    pub start: usize,
    pub end: usize,
}
/// Generate the model-driven page module with a shared layout plan and direct Rust row field accesses.
pub(super) fn module(
    nodes: &[BoxDef],
    groups: &[Group],
    title: &str,
    size: (i32, i32),
    virtual_height: Option<u16>,
    prefix_height: i32,
) -> Result<String, (usize, String)> {
    let schema = Schema::infer(nodes, groups)?;
    let mut out=format!("// Generated native Rust layout, keyed events and painting for {title:?}.\n/// Initial logical window dimensions.\npub const SIZE:(u32,u32)={size:?};\n");
    let parents: Vec<_> = nodes.iter().map(|n| n.parent).collect();
    let buttons: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| n.control.as_ref().map(|_| i))
        .collect();
    let (rules, behaviors) = super::conditions::tables(nodes, virtual_height, prefix_height);
    out.push_str(&rules);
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
                    .filter(|g| g.parent.is_none() && g.end <= *i)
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
    out.push_str("    ];\n    resolve_page(size, nodes.iter().map(|n| {let mut style=styles[n.template].clone(); if n.hidden {style.display=Display::None;} (n.parent,style)}).collect())\n}\n");
    writeln!(out,"/// Compute geometry with the default empty collections.\npub fn reflow(size:(u32,u32))->Result<Vec<[i32;4]>,String>{{\n    Ok(TEMPLATE.empty_layout(size)?.boxes)\n}}\n/// Resolve a newly opened page before its model supplies rows.\nfn page_geometry(size:(u32,u32))->Result<rustyui_canvas::PageGeometry,String>{{\n    TEMPLATE.empty_layout(size)\n}}\n/// Button definitions before row expansion.\npub static CONTROLS:rustyui_canvas::Controls=rustyui_canvas::Controls{{buttons:&[").unwrap();
    for _ in &buttons {
        out.push_str("    rustyui_canvas::Button {bounds:[0;4], target:None},\n");
    }
    writeln!(out,"],popovers:&[]}};\n/// Native page descriptor.\npub static PAGE:rustyui_canvas::Page<'static>=rustyui_canvas::Page{{title:{title:?},size:SIZE, controls:&CONTROLS, behaviors:&[{behaviors}], modals:&[], reflow:Some(page_geometry),button_nodes:&[{empty_buttons}]}};").unwrap();
    actions(&mut out, nodes)?;
    let (edits, sync) = super::forms::emit(nodes);
    let prepare_input = super::forms::measure(nodes);
    out.push_str(&edits);
    let nested = groups.iter().any(|g| g.parent.is_some());
    let (prepare, segments) = super::hierarchy::prepare(groups);
    let regions = super::surface_regions::bindings(&mut out, nodes, groups);
    let version_args = if nested && regions.is_none() {
        ""
    } else {
        "version,"
    };
    let version_name = if nested && regions.is_none() {
        "_version"
    } else {
        "version"
    };
    let method = if regions.is_some() {
        "set_surface_rows"
    } else if nested {
        "set_nested_rows"
    } else {
        "set_rows_with_model"
    };
    let segments = match regions {
        Some(reader) if nested => format!("{segments},{reader}"),
        Some(reader) => format!(",&[],{reader}"),
        None => segments,
    };
    let (bounds, types) = schema.generics();
    let props = if groups.is_empty() {
        let lifetime = if !schema
            .fields
            .values()
            .any(|v| *v == super::model_fields::Scalar::Text)
        {
            ""
        } else {
            "<'a>"
        };
        writeln!(
            out,
            "/// Borrowed labels for this page.\n#[derive(Default)] pub struct Props{lifetime} {{"
        )
        .unwrap();
        for (name, ty) in &schema.fields {
            writeln!(
                out,
                "/// Current label.\npub {name}:Option<{}>,",
                ty.ty(true)
            )
            .unwrap();
        }
        out.push_str("}\n");
        format!("Props{}", lifetime.replace("'a", "'_"))
    } else {
        schema.props(&mut out);
        format!("Props<'_,{types}>")
    };
    writeln!(out,"/// Synchronize using the current borrowed key sequence.\npub fn layout_with_props<{bounds}>(state:&mut rustyui_canvas::Interaction,props:&{props})->Result<(),String>{{layout_version(state,props,None)}}").unwrap();
    writeln!(out,"/// Synchronize native layout and input with the current ordered row identities.\nfn layout_version<{bounds}>(state:&mut rustyui_canvas::Interaction,props:&{props},{version_name}:Option<rustyui_canvas::RowVersion<'_>>)->Result<(),String>{{\n    let _=props;\n{prepare}\n    state.{method}(&PAGE,&TEMPLATE,&[").unwrap();
    for (i, g) in groups.iter().enumerate() {
        let source = super::hierarchy::source(g, i);
        let key = binding::rust_name(&g.decl.key);
        writeln!(out,"        rustyui_canvas::RowKeys{{name:{:?},len:{source}.len(),get:&|i| {source}[i].{key}()}},",g.decl.list).unwrap();
    }
    let mut model = String::new();
    for (i, n) in nodes.iter().enumerate() {
        let m = &n.model;
        if m.visible.is_some() || m.disabled.is_some() || m.hidden || m.inert {
            let value = |f: &str| expression(n, groups, f, "false");
            let hide = m
                .visible
                .as_ref()
                .map_or(m.hidden.to_string(), |f| format!("!{}", value(f)));
            let disable = m
                .disabled
                .as_ref()
                .map_or(m.inert.to_string(), |f| value(f));
            writeln!(model, "{i}=>({hide},{disable}),").unwrap();
        }
    }
    let mut selection = String::new();
    for (i, n) in nodes.iter().enumerate() {
        if let Some(v) = n
            .model
            .selected
            .as_deref()
            .map(|f| expression(n, groups, f, "false"))
            .or_else(|| n.model.chosen.map(|b| b.to_string()))
        {
            writeln!(selection, "{i}=>Some({v}),").unwrap();
        }
    }
    if !selection.is_empty() {
        selection =
            format!("state.set_row_selection(|node|match node.template {{{selection}_=>None}});");
    }
    let reader = if model.is_empty() {
        "None".into()
    } else {
        format!("Some(&|node:&rustyui_canvas::InstanceNode| match node.template {{{model} _=>(false,false)}})")
    };
    writeln!(out, "    ],&RULES,{version_args}{reader}{segments})?;\n{selection}\n{sync}\nOk(())\n}}\n/// Draw the current model with native hit regions and geometry in sync.\npub fn paint_with_props<{bounds}>(p:&mut impl rustyui_canvas::Painter,state:&mut rustyui_canvas::Interaction,props:&{props})->Result<(),String>{{\n    layout_version(state,props,None)?; {prepare_input} draw_mounted(p,state,props)\n}}").unwrap();
    if !groups.is_empty() && !nested {
        writeln!(out,"/// Draw using an application-owned key revision and optional backing-model membership.\npub fn paint_versioned<{bounds}>(p:&mut impl rustyui_canvas::Painter,state:&mut rustyui_canvas::Interaction,props:&{props},version:rustyui_canvas::RowVersion<'_>)->Result<(),String>{{layout_version(state,props,Some(version))?; {prepare_input} draw_mounted(p,state,props)}}").unwrap();
    }
    writeln!(out,"/// Paint already reconciled mounted controls.\nfn draw_mounted<{bounds}>(p:&mut impl rustyui_canvas::Painter,state:&rustyui_canvas::Interaction,props:&{props})->Result<(),String>{{ let _=props;").unwrap();
    paint::label_buffer(nodes, &mut out);
    out.push_str(&super::hierarchy::paint_rows(nodes, groups));
    let mut drawings = Vec::new();
    for (i, n) in nodes.iter().enumerate() {
        let fallback = format!("{:?}", n.fallback());
        let value = n
            .field
            .as_deref()
            .map_or_else(|| fallback.clone(), |f| expression(n, groups, f, &fallback));
        let mut drawing = paint::node(
            n,
            n.control
                .as_ref()
                .map(|_| "node.button.expect(\"compiled button\")"),
            &value,
            "node.selected.unwrap_or(false)",
            "i",
            (i > 0 && nodes[n.parent].clip_children).then_some("i"),
        );
        if let Some(f) = &n.model.fill {
            drawing = format!(
                "let w=((w as f32)*({}).clamp(0.0,1.0)).round() as i32;\n{drawing}",
                expression(n, groups, f, "0.0f32")
            );
        }
        if !drawing.is_empty() {
            drawings.push((i, drawing));
        }
    }
    emit_paint_loop(&mut out, &drawings);
    out.push_str("    state.paint_scrollbar(p)\n}\n");
    out.push_str(&crate::accessibility::emit(
        nodes
            .iter()
            .filter_map(|n| n.control.as_ref().map(|c| &c.name)),
    ));
    super::layers::emit(
        nodes,
        &mut out,
        &bounds,
        &props,
        "layout_with_props(state,self)",
        &format!("let props=self; {sync}{prepare_input} draw_mounted(p,state,props)"),
    );
    Ok(out)
}

/// Emit paint dispatch for drawable templates and skip empty pages and unrelated singleton instances.
fn emit_paint_loop(out: &mut String, drawings: &[(usize, String)]) {
    if drawings.is_empty() {
        return;
    }
    out.push_str("    for (i, node) in state.instances().iter().enumerate() {\n");
    let bounds = "        let Some([x,y,w,h])=state.paint_bounds(i)? else {continue;};\n";
    if let [(index, drawing)] = drawings {
        writeln!(out, "        if node.template!={index} {{continue;}}").unwrap();
        out.push_str(bounds);
        out.push_str(drawing);
    } else {
        out.push_str(bounds);
        out.push_str("        match node.template {\n");
        for (index, drawing) in drawings {
            writeln!(out, "            {index}=>{{\n{drawing}            }}").unwrap();
        }
        out.push_str("            _=>(),\n        }\n");
    }
    out.push_str("    }\n");
}

/// Generate a direct read from the owning application row or a page prop with an authored default.
pub(super) fn expression(n: &BoxDef, groups: &[Group], field: &str, default: &str) -> String {
    if let Some((_, f)) = field.split_once('.') {
        let mut g = n.group.unwrap();
        let owner = super::hierarchy::owner(n.group, groups, field).expect("validated field");
        let mut row = "node.row".to_owned();
        while g != owner {
            row = format!("ends_{g}.partition_point(|end| *end<={row})");
            g = groups[g].parent.unwrap();
        }
        let list = super::hierarchy::source(&groups[g], g);
        format!("{list}[{row}].{f}()")
    } else {
        format!("props.{field}.unwrap_or({default})")
    }
}
