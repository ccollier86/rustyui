//! Resolve shared design tokens and scope each component's flat stylesheet at build time.
use super::markup::Origin;
use crate::{screen_style, stylesheet, Diagnostic};
use std::{collections::BTreeMap, path::Path};

#[derive(Default)]
pub(crate) struct Theme {
    pub responsive: bool,
    tokens: BTreeMap<String, String>,
    pub global: String,
}

/// Check the limited grammar for a shared CSS custom property name.
fn token_name(key: &str) -> bool {
    key.strip_prefix("--").is_some_and(|s| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    })
}
impl Theme {
    /// Read literal custom properties in an optional leading :root followed by global class rules.
    pub fn parse(path: &Path, css: &str, responsive: bool) -> Result<Self, Diagnostic> {
        let mut result = Self {
            responsive,
            ..Default::default()
        };
        let masked = stylesheet::mask_comments(path, css, 0, css)?;
        let text = masked.trim_start();
        let mut offset = 0;
        if let Some(body) = text.strip_prefix(":root") {
            let body = body.trim_start().strip_prefix('{').ok_or_else(|| {
                Diagnostic::at(
                    path,
                    css,
                    masked.len() - text.len(),
                    "expected :root { --token: value }",
                )
            })?;
            let start = masked.len() - body.len();
            let end = body
                .find('}')
                .ok_or_else(|| Diagnostic::at(path, css, start, "unterminated theme rule"))?;
            result.tokens = stylesheet::declarations(path, css, start, &body[..end], |k, v| {
                if !token_name(k) || v.is_empty() || v.contains("var(") {
                    return Err("theme tokens require a --name and a literal CSS value".into());
                }
                Ok(v.to_owned())
            })?;
            offset = start + end + 1;
        }
        result.global = result.rules(path, css, offset, &masked[offset..], "")?;
        Ok(result)
    }
    /// Substitute an entire var(--token, fallback) expression; native property validation follows.
    fn property(&self, key: &str, raw: &str) -> Result<String, String> {
        let value = if let Some(arg) = raw.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
            let (token, fallback) = arg
                .split_once(',')
                .map_or((arg, None), |(a, b)| (a, Some(b.trim())));
            let token = token.trim();
            if !token_name(token) {
                return Err(format!("invalid theme token '{token}'"));
            }
            self.tokens
                .get(token)
                .map(String::as_str)
                .or(fallback)
                .ok_or_else(|| format!("missing theme token '{token}'"))?
        } else {
            raw
        };
        if self.responsive {
            crate::responsive::style::property(key, value)?;
        } else {
            screen_style::value(key, value)?;
        }
        Ok(value.to_owned())
    }
    /// Parse a flat stylesheet with original offsets and emit scoped, resolved browser CSS.
    fn rules(
        &self,
        path: &Path,
        source: &str,
        base: usize,
        css: &str,
        prefix: &str,
    ) -> Result<String, Diagnostic> {
        let rules = stylesheet::parse_rules(
            path,
            source,
            base,
            css,
            |k, v| self.property(k, v),
            if self.responsive {
                stylesheet::CONTROL_PAINT
            } else {
                stylesheet::BACKGROUND
            },
        )?;
        let mut out = String::new();
        for rule in rules {
            if rule.class.starts_with("rui-") {
                return Err(Diagnostic::at(
                    path,
                    source,
                    base,
                    "rui- is reserved for generated class names",
                ));
            }
            let selector = rule
                .class
                .strip_suffix(":selected")
                .map(|class| format!("{class}[aria-selected=\"true\"]"))
                .unwrap_or(rule.class);
            out.push_str(&format!(".{prefix}{selector} {{"));
            for (k, v) in rule.properties {
                out.push_str(&format!(" {k}:{v};"));
            }
            out.push_str(" }\n");
        }
        Ok(out)
    }
    /// Attach a component CSS diagnostic to its original line inside the containing template.
    pub(super) fn scoped(
        &self,
        css: &str,
        at: &Origin,
        prefix: &str,
    ) -> Result<String, Diagnostic> {
        self.rules(&at.path, css, 0, css, prefix).map_err(|e| {
            let (line, col) = e.position();
            Diagnostic::new(
                &at.path,
                at.line + line - 1,
                if line == 1 { at.col + col - 1 } else { col },
                e.message(),
            )
        })
    }
    /// Resolve all inline declarations using the same supported property and token grammar.
    pub(super) fn inline(&self, raw: &str, at: &Origin) -> Result<String, Diagnostic> {
        let values = stylesheet::declarations(&at.path, raw, 0, raw, |k, v| self.property(k, v))
            .map_err(|e| at.error(e.message()))?;
        Ok(values
            .into_iter()
            .map(|(k, v)| format!("{k}:{v}"))
            .collect::<Vec<_>>()
            .join(";"))
    }
}
