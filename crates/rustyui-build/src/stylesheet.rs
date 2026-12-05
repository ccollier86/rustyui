//! Compile flat CSS class rules to checked constants in source order.
use std::{collections::BTreeMap, path::Path};

use crate::{
    css_value::{parse_value, Value},
    Diagnostic,
};

pub(crate) const BACKGROUND: &[&str] = &["background-color"];
pub(crate) const CONTROL_PAINT: &[&str] = &[
    "background-color",
    "color",
    "border-color",
    "outline",
    "outline-offset",
];

pub(crate) struct Rule<T = Value> {
    pub class: String,
    pub properties: BTreeMap<String, T>,
}

/// Preserve byte positions while blanking CSS comments, including multiline comments.
pub(crate) fn mask_comments(
    path: &Path,
    source: &str,
    base: usize,
    css: &str,
) -> Result<String, Diagnostic> {
    let mut masked = String::with_capacity(css.len());
    let mut cursor = 0;
    while let Some(start) = css[cursor..].find("/*") {
        let start = cursor + start;
        masked.push_str(&css[cursor..start]);
        let end = css[start + 2..]
            .find("*/")
            .map(|n| start + n + 4)
            .ok_or_else(|| {
                Diagnostic::at(path, source, base + start, "unterminated CSS comment")
            })?;
        masked.extend(
            css.as_bytes()[start..end]
                .iter()
                .map(|&b| if b == b'\n' { '\n' } else { ' ' }),
        );
        cursor = end;
    }
    masked.push_str(&css[cursor..]);
    Ok(masked)
}

/// Parse only the documented selector and declaration grammar. Duplicate declarations use the last value.
pub(crate) fn parse(path: &Path, css: &str) -> Result<Vec<Rule>, Diagnostic> {
    parse_rules(path, css, 0, css, parse_value, &[])
}

/// Parse a flat CSS stylesheet with its value grammar and original document offset.
pub(crate) fn parse_rules<T>(
    path: &Path,
    source: &str,
    base: usize,
    css: &str,
    value: impl Fn(&str, &str) -> Result<T, String>,
    state_properties: &[&str],
) -> Result<Vec<Rule<T>>, Diagnostic> {
    let button_states = !state_properties.is_empty();
    let masked = mask_comments(path, source, base, css)?;
    let mut rules = Vec::new();
    let mut offset = 0;
    while offset < masked.len() {
        let tail = &masked[offset..];
        offset += tail.len() - tail.trim_start().len();
        if offset == masked.len() {
            break;
        }
        let (selector, body) = masked[offset..].split_once('{').ok_or_else(|| {
            Diagnostic::at(
                path,
                source,
                base + offset,
                "expected .class { declarations }",
            )
        })?;
        let normalized = selector
            .trim()
            .strip_suffix("[aria-selected=\"true\"]")
            .filter(|_| button_states)
            .map(|name| format!("{name}:selected"));
        let class = normalized
            .as_deref()
            .unwrap_or(selector)
            .trim()
            .strip_prefix('.')
            .filter(|s| {
                let (s, state) = s.split_once(':').unwrap_or((s, ""));
                if (normalized.is_some() || selector.contains(':'))
                    && !(button_states
                        && matches!(state, "hover" | "active" | "focus-visible" | "disabled")
                        || normalized.is_some())
                {
                    return false;
                }
                s.starts_with(|c: char| c.is_ascii_alphabetic())
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            })
            .ok_or_else(|| {
                Diagnostic::at(
                    path,
                    source,
                    base + offset,
                    "only a single .class selector is supported",
                )
            })?;
        offset += selector.len() + 1;
        let (block, _) = body
            .split_once('}')
            .ok_or_else(|| Diagnostic::at(path, source, base + offset, "expected closing '}'"))?;
        let properties = declarations(path, source, base + offset, block, &value)?;
        if class.contains(':') {
            if let Some(key) = properties
                .keys()
                .find(|p| !state_properties.contains(&p.as_str()))
            {
                return Err(Diagnostic::at(
                    path,
                    source,
                    base + offset,
                    format!(
                        "unsupported state property '{key}'; supported: {}",
                        state_properties.join(", ")
                    ),
                ));
            }
        }
        offset += block.len() + 1;
        rules.push(Rule {
            class: class.to_owned(),
            properties,
        });
    }
    Ok(rules)
}

/// Parse a declaration list for either a rule or a static inline style.
pub(crate) fn declarations<T>(
    path: &Path,
    source: &str,
    mut offset: usize,
    block: &str,
    parse: impl Fn(&str, &str) -> Result<T, String>,
) -> Result<BTreeMap<String, T>, Diagnostic> {
    let mut properties = BTreeMap::new();
    for declaration in block.split(';') {
        let start = offset + declaration.len() - declaration.trim_start().len();
        if !declaration.trim().is_empty() {
            let (key, value) = declaration
                .trim()
                .split_once(':')
                .ok_or_else(|| Diagnostic::at(path, source, start, "expected property: value"))?;
            let key = key.trim();
            let value = parse(key, value.trim())
                .map_err(|message| Diagnostic::at(path, source, start, message))?;
            if key == "border" {
                properties.remove("border-color");
            }
            let key = if key == "line-clamp" {
                "-webkit-line-clamp"
            } else {
                key
            };
            properties.insert(key.to_owned(), value);
        }
        offset += declaration.len() + 1;
    }
    Ok(properties)
}
