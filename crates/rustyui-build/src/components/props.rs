//! Type-check component parameters and forward authored values through nested instances.
use super::markup::Origin;
use crate::{binding, Diagnostic};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Text,
    Rows,
    Ratio,
    Rect,
    Samples,
    Bool,
    Number,
    Action,
    Id,
    Choice,
}
#[derive(Clone)]
pub(super) struct Parameter {
    pub kind: Kind,
    pub optional: bool,
    pub choices: Vec<String>,
}
#[derive(Clone)]
pub(super) enum Value {
    Literal(String),
    Binding(String),
    Local(String),
    Missing,
}
pub(super) type Arguments = BTreeMap<String, (Kind, Value)>;

/// Parse a component's declared named parameters, including optional ones.
pub(super) fn interface(
    spec: &str,
    at: &Origin,
) -> Result<BTreeMap<String, Parameter>, Diagnostic> {
    let mut result = BTreeMap::new();
    for entry in spec.split_ascii_whitespace() {
        let (key, ty) = entry
            .split_once(':')
            .ok_or_else(|| at.error("expected name:type or name?:type in props"))?;
        let name = key.trim_end_matches('?');
        binding::name(name).map_err(|e| at.error(e))?;
        if matches!(name, "class" | "id" | "style" | "slot" | "each" | "key") {
            return Err(at.error(format!("reserved prop '{name}'")));
        }
        let mut choices = Vec::new();
        let kind = match ty {
            "text" => Kind::Text,
            "rows" => Kind::Rows,
            "ratio" => Kind::Ratio,
            "rect" => Kind::Rect,
            "samples" => Kind::Samples,
            "bool" => Kind::Bool,
            "number" => Kind::Number,
            "action" => Kind::Action,
            "id" => Kind::Id,
            _ if ty.starts_with("enum(") && ty.ends_with(')') => {
                for value in ty[5..ty.len() - 1].split(',') {
                    if !value.starts_with(|c: char| c.is_ascii_lowercase())
                        || !value
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b == b'-' || b.is_ascii_digit())
                        || choices.iter().any(|c| c == value)
                    {
                        return Err(at.error(format!("invalid or duplicate enum choice '{value}'")));
                    }
                    choices.push(value.to_owned());
                }
                Kind::Choice
            }
            _ => return Err(at.error(format!("unknown prop type '{ty}'"))),
        };
        let optional = key != name;
        if kind == Kind::Rows && optional {
            return Err(at.error(
                "declare a required rows prop and pass an empty slice for an empty collection",
            ));
        }
        if key != name && key != format!("{name}?")
            || result
                .insert(
                    name.into(),
                    Parameter {
                        kind,
                        optional,
                        choices,
                    },
                )
                .is_some()
        {
            return Err(at.error(format!("invalid or duplicate prop '{key}'")));
        }
    }
    Ok(result)
}

/// Read a whole-value binding and reject interpolation or code inside braces.
pub(super) fn reference<'a>(s: &'a str, at: &Origin) -> Result<Option<&'a str>, Diagnostic> {
    if !s.contains(['{', '}']) {
        return Ok(None);
    }
    let key = s
        .strip_prefix('{')
        .and_then(|v| v.strip_suffix('}'))
        .ok_or_else(|| at.error("use a whole {prop} binding"))?;
    for part in key.split('.') {
        binding::name(part).map_err(|e| at.error(e))?;
    }
    Ok(Some(key))
}

/// Resolve a prop in the caller's scope; only view-level data becomes a generated Rust field.
pub(super) fn resolve(
    raw: &str,
    kind: Kind,
    args: Option<&Arguments>,
    id: impl Fn(&str) -> String,
    at: &Origin,
) -> Result<Value, Diagnostic> {
    if let Some(key) = reference(raw, at)? {
        if let Some(args) = args {
            let (actual, value) = args
                .get(key)
                .ok_or_else(|| at.error(format!("undeclared component prop '{key}'")))?;
            if *actual != kind {
                return Err(at.error(format!("prop '{key}' is {actual:?}, expected {kind:?}")));
            }
            return Ok(value.clone());
        }
        if matches!(kind, Kind::Action | Kind::Id | Kind::Choice) {
            return Err(at.error("actions, IDs and enum choices must be named at build time"));
        }
        return Ok(Value::Binding(key.into()));
    }
    match kind {
        Kind::Bool if !matches!(raw, "true" | "false") => {
            return Err(at.error("a bool prop requires true, false or a {field}"))
        }
        Kind::Action => {
            binding::variant(raw).map_err(|e| at.error(e))?;
        }
        Kind::Id if raw.is_empty() || raw.contains(char::is_whitespace) => {
            return Err(at.error("expected a nonempty element ID"))
        }
        Kind::Id => return Ok(Value::Literal(id(raw))),
        Kind::Rows => return Err(at.error("use a {field} binding for collection data")),
        Kind::Rect => return Err(at.error("use a {field} binding for a region rectangle")),
        Kind::Ratio | Kind::Samples | Kind::Number => {
            return Err(at.error("use a {field} binding for numeric or sample data"))
        }
        _ => (),
    }
    Ok(Value::Literal(raw.into()))
}
