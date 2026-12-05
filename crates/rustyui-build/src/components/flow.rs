//! Mark CSS flex containers so the browser preview places their children in normal flow.
use super::markup::{Child, Element};
use crate::{
    screen_style::{self, Value},
    stylesheet::{self, Rule},
    Diagnostic,
};
use std::path::Path;

/// Apply the ordinary static cascade for display and direction before serializing the preview.
pub(super) fn mark(root: &mut Element, css: &str, path: &Path) -> Result<(), Diagnostic> {
    let rules = stylesheet::parse_rules(
        path,
        css,
        0,
        css,
        screen_style::value,
        stylesheet::BACKGROUND,
    )?;
    walk(root, &rules)
}
/// Preserve component ownership and identify row or column flow from the classes and inline style.
fn walk(node: &mut Element, rules: &[Rule<Value>]) -> Result<(), Diagnostic> {
    let names: Vec<_> = node
        .attrs
        .get("class")
        .into_iter()
        .flat_map(|s| s.split_ascii_whitespace())
        .collect();
    let mut flex = false;
    let mut column = None;
    let mut apply = |values: &screen_style::Declarations| {
        flex |= values.contains_key("display");
        if let Some(Value::Column(value)) = values.get("flex-direction") {
            column = Some(*value);
        }
    };
    for rule in rules.iter().filter(|r| names.contains(&r.class.as_str())) {
        apply(&rule.properties);
    }
    if let Some(css) = node.attrs.get("style") {
        apply(
            &stylesheet::declarations(&node.origin.path, css, 0, css, screen_style::value)
                .map_err(|e| node.origin.error(e.message()))?,
        );
    }
    if flex || node.attrs.contains_key("data-flow") {
        let default = node.attrs.get("data-flow").map_or("row", String::as_str);
        let direction = column
            .map_or(default, |col| if col { "column" } else { "row" })
            .to_owned();
        node.attrs.insert("data-flow".into(), direction);
    }
    for child in &mut node.children {
        if let Child::Element(e) = child {
            walk(e, rules)?;
        }
    }
    Ok(())
}
