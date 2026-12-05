//! Emit the optional outline pass above the responsive page contents and below its top layers.
use super::{
    control_theme::{ink, offset, rgba, stroke, Stroke},
    BoxDef,
};
use std::fmt::Write;

/// Emit strokes for controls with outline declarations, preserving the clip owned by their scrollport or host surface.
pub(super) fn pass(nodes: &[BoxDef], mounted: bool) -> String {
    let mut blocks = Vec::new();
    for (i, n) in nodes.iter().enumerate() {
        let Some(control) = &n.control else { continue };
        let theme = &control.theme;
        if theme.outline.is_none_or(|s| s.width == 0) && !theme.changes("outline") {
            continue;
        }
        let node = if mounted { "i".into() } else { i.to_string() };
        let index = if mounted {
            "node.button.expect(\"compiled control\")".into()
        } else {
            nodes[..i]
                .iter()
                .filter(|n| n.control.is_some())
                .count()
                .to_string()
        };
        let selected = if mounted {
            "node.selected.unwrap_or(false)"
        } else {
            "false"
        };
        let ink = ink(nodes, i, mounted);
        let pen = |s: Stroke| format!("({}u16,{})", s.width, rgba(s.color, &ink));
        let value = theme.expression(
            "outline",
            theme.outline.map_or("(0u16,0u32)".into(), pen),
            &index,
            selected,
            |v| pen(stroke(v).unwrap()),
        );
        let gap = theme.expression(
            "outline-offset",
            format!("{}i32", theme.offset),
            &index,
            selected,
            |v| format!("{}i32", offset(v).unwrap()),
        );
        let body=format!("let (width,color)={value}; if width>0 {{state.paint_control_outline({node},p,{},width,{gap},color)?;}}",n.radius);
        blocks.push((i, body));
    }
    if blocks.is_empty() {
        return String::new();
    }
    if !mounted {
        return blocks
            .into_iter()
            .map(|(_, body)| format!("{{{body}}}\n"))
            .collect();
    }
    let mut out = String::from("for (i,node) in state.instances().iter().enumerate() {\n");
    if let [(i, body)] = blocks.as_slice() {
        writeln!(out, "if node.template=={i} {{{body}}}").unwrap();
    } else {
        out.push_str("match node.template {\n");
        for (i, body) in blocks {
            writeln!(out, "{i}=>{{{body}}}").unwrap();
        }
        out.push_str("_=>(),}\n");
    }
    out.push_str("}\n");
    out
}
