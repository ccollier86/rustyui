//! Assemble a generated screen module and its borrowed application-data interface.
use std::collections::BTreeMap;

/// Emit the HTML bar geometry as a static table with one shared sample-and-paint loop.
pub(crate) fn chart(name: &str, rows: &str, bottom: i32, limit: i32) -> String {
    format!("    for (i, &(x, y, width, height, color)) in [\n{rows}    ].iter().enumerate() {{\n        let (y, height) = match props.{name}.and_then(|s| s.get(i)) {{\n            Some(value) => {{\n                let height = (value.clamp(0.0, 1.0) * {limit}.0).round() as u32;\n                ({bottom} - height as i32, height)\n            }}\n            None => (y, height),\n        }};\n        p.rect(x, y, width, height, color)?;\n    }}\n")
}

/// Emit static hit regions, optional text props and the presentation entry points.
pub(crate) fn module(
    size: (i32, i32),
    controls: &str,
    fields: &BTreeMap<String, &'static str>,
    body: &str,
    availability: &str,
) -> String {
    let (w, h) = size;
    let mut out = format!("// Generated native painting and interaction for one fixed screen.\n/// Logical viewport size.\npub const SIZE: (u32,u32) = ({w},{h});\n{controls}\n");
    let mutable = if availability.is_empty() { "" } else { "mut " };
    out.push_str(&format!("/// Draw the screen in its initial state.\npub fn paint(p: &mut impl rustyui_canvas::Painter) -> Result<(),String> {{\n    paint_state(p, &{mutable}Default::default())\n}}\n"));
    out.push_str(&format!("/// Draw with interaction and the HTML defaults.\npub fn paint_state(p: &mut impl rustyui_canvas::Painter, state: &{mutable}rustyui_canvas::Interaction) -> Result<(),String> {{\n"));
    if !fields.is_empty() {
        let borrowed = fields.values().any(|ty| ty.starts_with("&'a "));
        let lifetime = if borrowed { "<'a>" } else { "" };
        let borrow = if borrowed { "<'_>" } else { "" };
        out.push_str(&format!("    paint_with_props(p, state, &Props::default())\n}}\n\n/// Host values for this frame. Omitted fields use the HTML defaults.\n#[derive(Default)]\npub struct Props{lifetime} {{\n"));
        for (field, ty) in fields {
            out.push_str(&format!(
                "    /// Override the {field} value.\n    pub {field}: Option<{ty}>,\n"
            ));
        }
        out.push_str(&format!("}}\n\n/// Paint using current host data and interaction state.\npub fn paint_with_props(p: &mut impl rustyui_canvas::Painter, state: &{mutable}rustyui_canvas::Interaction, props: &Props{borrow}) -> Result<(),String> {{\n"));
    }
    out.push_str("    let _ = state;\n");
    out.push_str(availability);
    out.push_str(body);
    out.push_str("    Ok(())\n}\n");
    out
}
