//! Resolve classes, DOM IDs and typed native binding sites in the component that authored them.
use super::{
    markup::{Child, Element, Origin},
    props::{self, Arguments, Kind, Value},
    styles::Theme,
};
use crate::Diagnostic;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Scope {
    pub page_flags: Arguments,
    pub row_aliases: Vec<String>,
    pub args: Option<Arguments>,
    pub classes: String,
    pub ids: String,
    pub root_id: Option<(String, String)>,
    pub slots: BTreeMap<String, Vec<Child>>,
}
impl Scope {
    /// Resolve an owner's private ID or its externally assigned root ID.
    pub fn id(&self, id: &str) -> String {
        if let Some((local, public)) = &self.root_id {
            if local == id {
                return public.clone();
            }
        }
        format!("{}{id}", self.ids)
    }
    /// Scope local class names while retaining variant selectors in the stylesheet.
    pub fn classes(&self, names: &str, at: &Origin) -> Result<String, Diagnostic> {
        let mut classes = Vec::new();
        for name in names.split_ascii_whitespace() {
            let value = match self.argument(name, Kind::Choice, at)? {
                Value::Literal(v) => v,
                Value::Missing => continue,
                Value::Binding(_) | Value::Local(_) => {
                    return Err(at.error("class variants require a build-time enum choice"))
                }
            };
            if value.starts_with("rui-") {
                return Err(at.error("rui- is reserved for generated classes"));
            }
            classes.push(format!("{}{value}", self.classes));
        }
        Ok(classes.join(" "))
    }
    /// Resolve an instance argument with the type expected by its recipient.
    pub fn argument(&self, raw: &str, kind: Kind, at: &Origin) -> Result<Value, Diagnostic> {
        if let Some((_, value)) =
            props::reference(raw, at)?.and_then(|name| self.page_flags.get(name))
        {
            if kind != Kind::Bool {
                return Err(at.error("a page flag requires a boolean binding"));
            }
            return Ok(value.clone());
        }
        if let Some((alias, field)) =
            props::reference(raw, at)?.and_then(|name| name.split_once('.'))
        {
            if !self.row_aliases.iter().any(|a| a == alias) || field.contains('.') {
                return Err(at.error(format!("unknown row binding '{alias}.{field}'")));
            }
            if !matches!(
                kind,
                Kind::Text | Kind::Ratio | Kind::Rect | Kind::Bool | Kind::Rows | Kind::Number
            ) {
                return Err(at.error("this binding requires a build-time name"));
            }
            return Ok(Value::Binding(format!("{alias}.{field}")));
        }
        props::resolve(raw, kind, self.args.as_ref(), |id| self.id(id), at)
    }
    /// Resolve IDs, class names, constants and live data references on one native element.
    pub fn native(&self, e: &mut Element, theme: &Theme) -> Result<(), Diagnostic> {
        if e.attrs.keys().any(|name| name.starts_with("data-rui-")) {
            return Err(e
                .origin
                .error("data-rui- attributes are reserved for the compiler"));
        }
        if let Some(v) = e.attrs.get_mut("id") {
            *v = self.id(v);
        }
        if let Some(v) = e.attrs.get_mut("class") {
            *v = self.classes(v, &e.origin)?;
        }
        if let Some(v) = e.attrs.get_mut("style") {
            *v = theme.inline(v, &e.origin)?;
        }
        if e.tag == "img" {
            if let Some(src) = e.attrs.remove("src") {
                match self.argument(&src, Kind::Text, &e.origin)? {
                    Value::Binding(field) => {
                        e.attrs.insert("data-rui-src".into(), field);
                    }
                    Value::Literal(value) => {
                        e.attrs.insert("src".into(), value);
                    }
                    Value::Missing => {
                        e.attrs.insert("src".into(), String::new());
                    }
                    Value::Local(_) => return Err(e.origin.error("image source requires text")),
                }
            }
        }
        for (attr, kind) in [
            ("data-text", Kind::Text),
            ("data-fill", Kind::Ratio),
            ("data-region", Kind::Rect),
            (
                "data-value",
                if e.tag == "input"
                    && matches!(
                        e.attrs.get("type").map(String::as_str),
                        Some("search" | "text")
                    )
                {
                    Kind::Text
                } else {
                    Kind::Number
                },
            ),
            ("data-open", Kind::Bool),
            ("data-toggle", Kind::Bool),
            ("data-if", Kind::Bool),
            ("data-disabled", Kind::Bool),
            ("data-samples", Kind::Samples),
            ("data-action", Kind::Action),
            ("popovertarget", Kind::Id),
            ("commandfor", Kind::Id),
            ("aria-controls", Kind::Id),
            ("command", Kind::Choice),
            ("data-place", Kind::Choice),
            (
                "aria-selected",
                if theme.responsive {
                    Kind::Bool
                } else {
                    Kind::Choice
                },
            ),
        ] {
            let Some(raw) = e.attrs.remove(attr) else {
                continue;
            };
            let value = if raw.contains(['{', '}'])
                || attr == "aria-selected"
                || matches!(kind, Kind::Id | Kind::Action | Kind::Choice)
            {
                self.argument(&raw, kind, &e.origin)?
            } else if self.args.is_some() {
                return Err(e.origin.error(format!(
                    "use a declared {{prop}} for {attr} inside a component"
                )));
            } else {
                Value::Binding(raw)
            };
            match value {
                Value::Missing => (),
                Value::Local(slot) => {
                    let key = match attr {
                        "data-if" => "data-rui-if",
                        "data-disabled" => "data-rui-disabled",
                        "data-toggle" => "data-rui-toggle",
                        _ => {
                            return Err(e
                                .origin
                                .error(format!("component state cannot supply {attr}")))
                        }
                    };
                    e.attrs.insert(key.into(), slot);
                }
                _ if attr == "data-toggle" => {
                    return Err(e.origin.error("toggle requires a component-local {flag}"))
                }
                Value::Binding(v) => {
                    e.attrs.insert(attr.into(), v);
                }
                Value::Literal(v) if attr == "data-value" && kind == Kind::Text => {
                    e.attrs.insert("value".into(), v);
                }
                Value::Literal(v) if kind == Kind::Text => {
                    e.children = vec![Child::Text(v)];
                }
                Value::Literal(_) if attr == "data-open" => {
                    return Err(e.origin.error("open requires a writable {field}"))
                }
                Value::Literal(v) if attr == "aria-selected" => {
                    e.attrs.insert(attr.into(), v);
                }
                Value::Literal(v) if kind == Kind::Bool => {
                    let (html, set) = if attr == "data-if" {
                        ("hidden", v == "false")
                    } else {
                        ("disabled", v == "true")
                    };
                    if set {
                        e.attrs.insert(html.into(), String::new());
                    } else {
                        e.attrs.remove(html);
                    }
                }
                Value::Literal(v) => {
                    e.attrs.insert(attr.into(), v);
                }
            }
        }
        Ok(())
    }
}
