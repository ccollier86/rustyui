//! Add Chromium's multiline box declarations to the browser copy of a clamped native text leaf.
use super::markup::{Child, Element};
use crate::{responsive::style, stylesheet, Diagnostic};
use std::path::Path;

/// Expand the line clamp convenience on the preview tree after native emission.
pub(super) fn prepare(root: &mut Element, path: &Path, css: &str) -> Result<(), Diagnostic> {
    let rules = stylesheet::parse_rules(
        path,
        css,
        0,
        css,
        style::property,
        stylesheet::CONTROL_PAINT,
    )?;
    visit(root, &rules, path)
}

/// Resolve the authored height and clamp from the same scoped rules and inline style as native.
fn visit(
    node: &mut Element,
    rules: &[stylesheet::Rule<String>],
    path: &Path,
) -> Result<(), Diagnostic> {
    let classes = node.attrs.get("class").map_or("", String::as_str);
    let mut clamp = None;
    let mut height = false;
    for rule in rules
        .iter()
        .filter(|r| classes.split_ascii_whitespace().any(|c| c == r.class))
    {
        if let Some(v) = rule.properties.get("-webkit-line-clamp") {
            clamp = Some(v.clone());
        }
        height |= rule.properties.contains_key("height");
    }
    let inline = node.attrs.get("style").map_or("", String::as_str);
    let inline_props = stylesheet::declarations(path, inline, 0, inline, style::property)?;
    if let Some(v) = inline_props.get("-webkit-line-clamp") {
        clamp = Some(v.clone());
    }
    height |= inline_props.contains_key("height");
    if let Some(lines) = clamp {
        let declaration = node.attrs.entry("style".into()).or_default();
        declaration.push_str(";display:-webkit-box;-webkit-box-orient:vertical;white-space:normal;overflow:hidden;overflow-wrap:anywhere");
        if !height {
            declaration.push_str(&format!(";height:{lines}em"));
        }
    }
    for child in &mut node.children {
        if let Child::Element(e) = child {
            visit(e, rules, path)?;
        }
    }
    Ok(())
}
