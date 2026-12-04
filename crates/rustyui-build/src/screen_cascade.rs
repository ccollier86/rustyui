//! Resolve fixed-screen class rules and inline style precedence at build time.
use crate::{
    screen_style::{self, Declarations, Value},
    stylesheet::{declarations, Rule},
    Diagnostic,
};
use roxmltree::Node;
use std::path::Path;

/// Compute static class precedence and overlay validated inline declarations.
pub(crate) fn style(
    path: &Path,
    source: &str,
    rules: &[Rule<Value>],
    n: Node<'_, '_>,
) -> Result<Declarations, Diagnostic> {
    let mut result = Declarations::new();
    let names: Vec<_> = n
        .attribute("class")
        .unwrap_or("")
        .split_ascii_whitespace()
        .collect();
    for name in &names {
        if !rules
            .iter()
            .any(|r| r.class.split(':').next() == Some(*name))
        {
            return Err(Diagnostic::at(
                path,
                source,
                n.range().start,
                format!("undefined screen class '{name}'"),
            ));
        }
    }
    for rule in rules {
        if let Some((base, _)) = rule.class.split_once(':') {
            if names.contains(&base) && !n.has_tag_name("button") {
                return Err(Diagnostic::at(
                    path,
                    source,
                    n.range().start,
                    "interactive state selectors require a button",
                ));
            }
        }
        if names.contains(&rule.class.as_str()) {
            result.extend(rule.properties.clone());
        }
    }
    if let Some(a) = n.attribute_node("style") {
        let r = a.range_value();
        let value = a.value();
        let inline = if value == &source[r.clone()] {
            declarations(path, source, r.start, value, screen_style::value)?
        } else {
            declarations(path, value, 0, value, screen_style::value)
                .map_err(|err| Diagnostic::at(path, source, r.start, err.message()))?
        };
        result.extend(inline);
    }
    Ok(result)
}
