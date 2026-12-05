//! Generate native paint operations for a box shared by fixed-count and keyed responsive pages.
use super::BoxDef;
use std::fmt::Write;

/// Keep rectangular opaque backgrounds on the original fast path.
fn fill(color: u32, radius: u16) -> String {
    if color as u8 == 255 && radius == 0 {
        format!("p.rect(x,y,w as u32,h as u32,0x{:06x})?;", color >> 8)
    } else {
        format!("p.panel([x,y,w,h],{radius},0x{color:08x})?;")
    }
}
/// Emit a box fill, its input-dependent colors and its single-line text using the supplied native expressions.
pub(super) fn node(
    n: &BoxDef,
    ink: &str,
    index: Option<&str>,
    value: &str,
    selected: &str,
    live_node: &str,
    clip_node: Option<&str>,
) -> String {
    let mut drawing = String::new();

    if let (Some(index), Some(control)) = (index, &n.control) {
        for (state, color) in control.backgrounds.iter().rev() {
            let condition = if *state == "selected" {
                selected.to_owned()
            } else {
                format!("state.{state}({index})")
            };
            write!(
                drawing,
                "        if {condition} {{ {} }} else ",
                fill(*color, n.radius)
            )
            .unwrap();
        }
    }
    if let Some(color) = n.background {
        if drawing.is_empty() {
            writeln!(drawing, "        {}", fill(color, n.radius)).unwrap();
        } else {
            writeln!(drawing, "{{ {} }}", fill(color, n.radius)).unwrap();
        }
    } else if let Some(last) = drawing.strip_suffix(" else ") {
        drawing = format!("{last}\n");
    }
    let border = n
        .control
        .as_ref()
        .and_then(|c| c.theme.border)
        .filter(|b| b.width > 0);
    if let (Some(border), Some(control), Some(index)) = (border, &n.control, index) {
        use super::control_theme::{rgba, stroke_color};
        let color = control.theme.expression(
            "border-color",
            rgba(border.color, ink),
            index,
            selected,
            |v| rgba(stroke_color(v).unwrap(), ink),
        );
        writeln!(
            drawing,
            "rustyui_canvas::paint_stroke(p,[x,y,w,h],{},{},-{}, {color})?;",
            n.radius, border.width, border.width
        )
        .unwrap();
    }
    if let (Some(f), Some(index)) = (&n.input, index) {
        use super::forms::Input;
        let name = &f.name;
        match &f.input {
            Input::Range { spec, initial } => {
                let track = n.background.map_or(0x586575, |c| c >> 8);
                writeln!(drawing,"({spec}).paint(p,[x,y,w,h],props.{name}.unwrap_or({initial}),0x{track:06x},{ink},state.focus_visible({index}))?;").unwrap();
            }
            Input::Text { value, placeholder } => {
                writeln!(drawing,"state.paint_text_input({index},p,[x,y,w,h],{},{ink},props.{name}.unwrap_or({value:?}),{placeholder:?})?;",n.size).unwrap();
            }
        }
    }
    if let Some(icon) = &n.icon {
        writeln!(
            drawing,
            "        rustyui_canvas::paint_icon(p,[x,y,w,h],({},{}),&{:?},{ink})?;",
            icon.width, icon.height, icon.rects
        )
        .unwrap();
    }
    if let Some(media) = &n.media {
        media.paint(&mut drawing, live_node, value);
    } else if !n.label.is_empty() || n.field.is_some() {
        if let Some(b) = border {
            let width = b.width;
            writeln!(drawing,"let (x,y,w)=(x.saturating_add({width}),y.saturating_add({width}),w.saturating_sub({}).max(0));",u32::from(width)*2).unwrap();
            if n.lines.is_some() {
                writeln!(
                    drawing,
                    "let h=h.saturating_sub({}).max(0);",
                    u32::from(width) * 2
                )
                .unwrap();
            }
        }
        let face = if n.bold { "Bold" } else { "Sans" };
        if let Some(lines) = n.lines {
            writeln!(drawing,"        p.paragraph([x,y,w,h],{lines},rustyui_canvas::Face::{face},{},{ink},{value})?;",n.size).unwrap();
        } else {
            writeln!(drawing,"        p.ellipsized((x,y,w as u32),rustyui_canvas::Face::{face},{},{ink},{value})?;",n.size).unwrap();
        }
    }
    if n.model.region.is_some() && !drawing.is_empty() {
        return format!("        state.paint_surface_control({live_node},p,|p,[x,y,w,h]| {{\n            let _=(w,h);\n{drawing}            Ok(())\n        }})?;\n");
    }
    if let Some(node) = clip_node.filter(|_| !drawing.is_empty()) {
        return format!("        state.with_node_clip({node},p,|p| {{\n{drawing}            Ok(())\n        }})?;\n");
    }
    drawing
}
