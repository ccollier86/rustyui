//! Populate a responsive browser preview from an optional page-local design fixture at build time.
use super::markup::{Child, Element};
use crate::{each::Each, Diagnostic};
use serde_json::{Map, Value};
use std::{
    collections::BTreeSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(crate) struct Samples {
    path: PathBuf,
    fields: Map<String, Value>,
}

impl Samples {
    /// Read the optional sibling JSON file, preserving the location of syntax errors.
    pub fn for_page(page: &Path) -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let path = page.with_extension("preview.json");
        match fs::read_to_string(&path) {
            Ok(source) => Ok(Some(Self::parse(&path, &source)?)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", path.display()).into()),
        }
    }

    /// Require a named sample-property object with the same field names as the generated props.
    pub(super) fn parse(path: &Path, json: &str) -> Result<Self, Diagnostic> {
        let fields = serde_json::from_str(json).map_err(|e| {
            Diagnostic::new(path, e.line().max(1), e.column().max(1), e.to_string())
        })?;
        Ok(Self {
            path: path.into(),
            fields,
        })
    }

    /// Fill authored labels and repeat components in a preview-only copy of the expanded page.
    pub(super) fn populate(&self, root: &mut Element) -> Result<(), Diagnostic> {
        let mut allowed = BTreeSet::new();
        names(root, &mut allowed);
        if let Some(unknown) = self
            .fields
            .keys()
            .find(|k| k.as_str() != "$comment" && !allowed.contains(k.as_str()))
        {
            return Err(self.error(format!("unknown preview property '{unknown}'")));
        }
        self.visit(root, &mut Vec::new())
    }

    /// Locate schema errors in the fixture and include the named row or property in the message.
    fn error(&self, msg: String) -> Diagnostic {
        Diagnostic::new(&self.path, 1, 1, msg)
    }

    /// Read a sample from the current row or page using the same lexical scope as generated bindings.
    fn lookup<'a>(
        &'a self,
        field: &str,
        row: &[(String, &'a Value)],
    ) -> Result<Option<&'a Value>, Diagnostic> {
        if let Some((alias, name)) = field.split_once('.') {
            let (_, item) = row
                .iter()
                .rev()
                .find(|(owner, _)| owner == alias)
                .ok_or_else(|| self.error(format!("missing sample row for {field}")))?;
            return item
                .get(name)
                .map(Some)
                .ok_or_else(|| self.error(format!("missing preview field '{field}'")));
        }
        Ok(self.fields.get(field))
    }
    /// Substitute one node's text and materialize keyed children in model order.
    fn visit<'a>(
        &'a self,
        node: &mut Element,
        row: &mut Vec<(String, &'a Value)>,
    ) -> Result<(), Diagnostic> {
        if let Some(field) = node.attrs.get("data-region") {
            let rect = self
                .lookup(field, row)?
                .and_then(Value::as_array)
                .and_then(|items| <&[Value; 4]>::try_from(items.as_slice()).ok())
                .and_then(|items| {
                    let value = |i: usize| i32::try_from(items[i].as_i64()?).ok();
                    Some([value(0)?, value(1)?, value(2)?, value(3)?])
                })
                .ok_or_else(|| {
                    self.error(format!(
                        "preview region '{field}' requires [x, y, width, height] in i32 pixels"
                    ))
                })?;
            let [x, y, w, h] = rect;
            if w <= 0 || h <= 0 {
                node.attrs.insert("hidden".into(), String::new());
            }
            node.attrs
                .entry("style".into())
                .or_default()
                .push_str(&format!(
                    ";left:{x}px;top:{y}px;width:{}px;height:{}px",
                    w.max(0),
                    h.max(0)
                ));
        }
        for (attr, target) in [
            ("data-if", "hidden"),
            ("data-disabled", "disabled"),
            ("aria-selected", "aria-selected"),
            ("data-fill", "style"),
        ] {
            let Some(field) = node.attrs.get(attr).cloned() else {
                continue;
            };
            if attr == "aria-selected" && matches!(field.as_str(), "true" | "false") {
                continue;
            }
            let Some(value) = self.lookup(&field, row)? else {
                continue;
            };
            if attr == "data-fill" {
                let ratio = value.as_f64().ok_or_else(|| {
                    self.error(format!("preview ratio '{field}' requires a number"))
                })?;
                node.attrs
                    .entry("style".into())
                    .or_default()
                    .push_str(&format!(
                        ";transform-origin:left;transform:scaleX({})",
                        ratio.clamp(0.0, 1.0)
                    ));
            } else {
                let yes = value.as_bool().ok_or_else(|| {
                    self.error(format!("preview flag '{field}' requires a boolean"))
                })?;
                if attr == "aria-selected" {
                    node.attrs.insert(target.into(), yes.to_string());
                } else if yes == (attr == "data-disabled") {
                    node.attrs.insert(target.into(), String::new());
                }
            }
        }
        if let Some(field) = node.attrs.get("data-value") {
            if let Some(value) = self.lookup(field, row)? {
                let value = if node.attrs.get("type").is_some_and(|t| t == "range") {
                    value
                        .as_i64()
                        .and_then(|n| i32::try_from(n).ok())
                        .map(|n| n.to_string())
                        .ok_or_else(|| {
                            self.error(format!("preview range '{field}' requires an i32"))
                        })?
                } else {
                    value
                        .as_str()
                        .ok_or_else(|| {
                            self.error(format!("preview text '{field}' requires a string"))
                        })?
                        .to_string()
                };
                node.attrs.insert("value".into(), value);
            }
        }
        let image = node.attrs.contains_key("data-rui-src");
        if let Some(field) = node
            .attrs
            .get("data-text")
            .or_else(|| node.attrs.get("data-rui-src"))
        {
            let value = if let Some((alias, name)) = field.split_once('.') {
                let (_, item) = row
                    .iter()
                    .rev()
                    .find(|(owner, _)| owner == alias)
                    .ok_or_else(|| self.error(format!("missing sample row for {field}")))?;
                Some(item.get(name).ok_or_else(|| {
                    self.error(format!("missing preview text '{field}' in {item}"))
                })?)
            } else {
                self.fields.get(field)
            };
            if let Some(value) = value {
                let text = value.as_str().ok_or_else(|| {
                    self.error(format!("preview text '{field}' requires a string"))
                })?;
                if image {
                    node.attrs.insert("src".into(), text.into());
                } else {
                    let prefix = node.attrs.get("data-rui-prefix").map_or("", String::as_str);
                    let suffix = node.attrs.get("data-rui-suffix").map_or("", String::as_str);
                    node.children = vec![Child::Text(format!("{prefix}{text}{suffix}"))];
                }
            }
        }
        let mut children = Vec::new();
        for child in std::mem::take(&mut node.children) {
            match child {
                Child::Element(mut e) if e.attrs.contains_key("each") => {
                    let each = e.require("each")?;
                    let decl =
                        Each::parse(&each, &e.require("key")?).map_err(|m| e.origin.error(m))?;
                    let Some(value) = self.lookup(&decl.list, row)? else {
                        continue;
                    };
                    let rows = value.as_array().ok_or_else(|| {
                        self.error(format!(
                            "preview collection '{}' requires an array",
                            decl.list
                        ))
                    })?;
                    let mut keys = BTreeSet::new();
                    for (i, item) in rows.iter().enumerate() {
                        let key = item.get(&decl.key).and_then(Value::as_u64).ok_or_else(|| {
                            self.error(format!(
                                "{}[{i}].{} requires an unsigned integer",
                                decl.list, decl.key
                            ))
                        })?;
                        if !keys.insert(key) {
                            return Err(self
                                .error(format!("duplicate preview key {key} in '{}'", decl.list)));
                        }
                        let mut instance = e.clone();
                        instance
                            .attrs
                            .insert("data-preview-key".into(), key.to_string());
                        row.push((decl.alias.clone(), item));
                        self.visit(&mut instance, row)?;
                        row.pop();
                        children.push(Child::Element(instance));
                    }
                }
                Child::Element(mut e) => {
                    self.visit(&mut e, row)?;
                    children.push(Child::Element(e));
                }
                other => children.push(other),
            }
        }
        node.children = children;
        Ok(())
    }
}

/// Collect page-level fixture names, including bindings inside empty repeated subtrees.
fn names(node: &Element, fields: &mut BTreeSet<String>) {
    for attr in [
        "data-if",
        "data-disabled",
        "aria-selected",
        "data-fill",
        "data-value",
    ] {
        if let Some(field) = node
            .attrs
            .get(attr)
            .filter(|f| !f.contains('.') && !matches!(f.as_str(), "true" | "false"))
        {
            fields.insert(field.clone());
        }
    }
    if let Some(name) = node
        .attrs
        .get("data-text")
        .or_else(|| node.attrs.get("data-rui-src"))
        .filter(|n| !n.contains('.'))
    {
        fields.insert(name.clone());
    }
    if let Some(name) = node
        .attrs
        .get("each")
        .and_then(|e| e.split_ascii_whitespace().next())
    {
        fields.insert(name.into());
    }
    for child in &node.children {
        if let Child::Element(e) = child {
            names(e, fields);
        }
    }
}
