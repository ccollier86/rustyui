//! Validate keyed host buttons and emit slot measurement and rectangle bindings for their owning view.
use super::{
    rows::{expression, Group},
    style::Css,
    BoxDef,
};
use roxmltree::Node;
use std::fmt::Write;

/// Require a keyed leaf button directly inside a surface and reject CSS geometry that the host supplies.
pub(super) fn validate(n: Node<'_, '_>, css: &Css) -> Result<(), String> {
    let Some(field) = n.attribute("data-region") else {
        return Ok(());
    };
    if !n.has_tag_name("button")
        || !n.has_attribute("each")
        || !n
            .parent_element()
            .is_some_and(|p| p.has_tag_name("surface"))
        || n.children().any(|c| c.is_element())
        || !field.contains('.')
    {
        return Err("data-region requires a keyed leaf button directly inside a surface and a row rectangle binding".into());
    }
    if let Some(property) = css.keys().find(|p| {
        !matches!(
            p.as_str(),
            "border"
                | "border-color"
                | "outline"
                | "outline-offset"
                | "background-color"
                | "border-radius"
                | "color"
                | "font-size"
                | "font-weight"
        )
    }) {
        return Err(format!(
            "data-region supplies the button's geometry; remove '{property}'"
        ));
    }
    Ok(())
}
/// Emit the sparse per-row rectangle reader plus measured geometry for its fixed named surfaces.
pub(super) fn bindings(out: &mut String, nodes: &[BoxDef], groups: &[Group]) -> Option<String> {
    let mut arms = String::new();
    let mut parents = std::collections::BTreeSet::new();
    for (i, n) in nodes.iter().enumerate() {
        if let Some(field) = &n.model.region {
            let value = expression(n, groups, field, "[0;4]");
            writeln!(arms, "{i}=>Some({value}),").unwrap();
            parents.insert(n.parent);
        }
    }
    if parents.is_empty() {
        return None;
    }
    out.push_str("/// Measure a named surface with projected controls after resize and before supplying its visible rows.\npub fn surface_slot(state:&rustyui_canvas::Interaction,id:&str)->Option<rustyui_canvas::MediaSlot<'static>>{match id {\n");
    for i in parents {
        let m = nodes[i].media.as_ref().expect("validated surface");
        let empty = i - groups
            .iter()
            .filter(|g| g.parent.is_none() && g.end <= i)
            .map(|g| g.end - g.start)
            .sum::<usize>();
        writeln!(out,"{id:?}=>state.measured_surface({i},{empty},{id:?},{alt:?},rustyui_canvas::ObjectFit::{fit}),",id=m.source,alt=m.alt,fit=m.fit).unwrap();
    }
    out.push_str("_=>None,}}\n");
    Some(format!(
        "&|node:&rustyui_canvas::InstanceNode|match node.template {{{arms}_=>None}}"
    ))
}
