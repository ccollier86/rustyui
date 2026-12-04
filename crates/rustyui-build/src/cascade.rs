//! Resolve static class declarations in stylesheet source order.
use crate::{css_value::Style, stylesheet::Rule};

/// Resolve static classes by stylesheet order and reject declarations unusable on this widget.
pub(crate) fn resolve(rules: &[Rule], classes: &str, allowed: &[&str]) -> Result<Style, String> {
    let names: Vec<_> = classes.split_ascii_whitespace().collect();
    for name in &names {
        if !rules.iter().any(|r| r.class == *name) {
            return Err(format!("undefined CSS class '{name}'"));
        }
    }
    let mut result = Style::new();
    for rule in rules.iter().filter(|r| names.contains(&r.class.as_str())) {
        for (prop, value) in &rule.properties {
            if !allowed.contains(&prop.as_str()) {
                return Err(format!(
                    "'.{}' sets '{prop}', unsupported on this element",
                    rule.class
                ));
            }
            result.insert(prop.clone(), *value);
        }
    }
    Ok(result)
}
