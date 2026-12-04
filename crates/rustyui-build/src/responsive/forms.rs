//! Lower responsive search fields and seek sliders to controlled Rust props and typed edits.
use super::{model_fields::Scalar, BoxDef};
use crate::{binding, screen_range};
use roxmltree::Node;
use std::{collections::BTreeMap, fmt::Write};

pub(super) struct Field {
    pub name: String,
    pub input: Input,
}
pub(super) enum Input {
    Range { spec: String, initial: i32 },
    Text { value: String, placeholder: String },
}
impl Field {
    /// Return the native scalar type of this controlled field.
    pub fn kind(&self) -> Scalar {
        match self.input {
            Input::Range { .. } => Scalar::Number,
            Input::Text { .. } => Scalar::Text,
        }
    }
    /// Lower input behavior into a native control descriptor.
    pub fn command(&self) -> String {
        match &self.input {
            Input::Range { spec, .. } => format!("Range({spec})"),
            Input::Text { .. } => "TextInput".into(),
        }
    }
}
/// Check the authored form contract and preserve type-specific defaults.
pub(super) fn read(n: Node<'_, '_>, group: Option<usize>) -> Result<Option<Field>, String> {
    if !n.has_tag_name("input") {
        return Ok(None);
    }
    if group.is_some() {
        return Err(
            "editable controls currently bind to page fields; place the input outside each".into(),
        );
    }
    if n.attribute("aria-label").unwrap_or("").trim().is_empty() {
        return Err("an input requires an aria-label".into());
    }
    let raw = binding::name(
        n.attribute("data-value")
            .ok_or("use data-value to bind the input to a Rust field")?,
    )?;
    let input = match n.attribute("type") {
        Some("range") => {
            if n.has_attribute("placeholder") || n.has_attribute("data-action") {
                return Err("a seek control emits numeric edits; placeholder and submit belong on text inputs".into());
            }
            let s = screen_range::definition(n)?;
            Input::Range {
                spec: s.spec,
                initial: s.initial,
            }
        }
        Some("text" | "search") => {
            if ["min", "max", "step"].iter().any(|a| n.has_attribute(*a)) {
                return Err("numeric bounds belong on a range input".into());
            }
            Input::Text {
                value: n.attribute("value").unwrap_or("").into(),
                placeholder: n.attribute("placeholder").unwrap_or("").into(),
            }
        }
        _ => return Err("choose input type text, search or range".into()),
    };
    Ok(Some(Field {
        name: binding::rust_name(raw),
        input,
    }))
}
/// Generate edit decoding and synchronize model values with the appropriate mounted input.
pub(super) fn emit(nodes: &[BoxDef]) -> (String, String) {
    let mut variants = BTreeMap::new();
    let mut arms = String::new();
    let mut sync = String::new();
    for (control, n) in nodes.iter().filter(|n| n.control.is_some()).enumerate() {
        let Some(f) = &n.input else { continue };
        let name = &f.name;
        let variant = binding::variant(name.trim_start_matches("r#")).unwrap();
        let (tag, ty, read, apply) = match &f.input {
            Input::Range { initial, spec } => (
                "Range",
                "i32",
                "value",
                format!(
                    "state.set_range_value(i,({spec}).snap(props.{name}.unwrap_or({initial})));"
                ),
            ),
            Input::Text { value, .. } => (
                "Text",
                "String",
                "value.to_owned()",
                format!("state.sync_text_input(i,{control},props.{name}.unwrap_or({value:?}));"),
            ),
        };
        variants.insert(variant.clone(), ty);
        writeln!(arms,"rustyui_canvas::Edit::{tag}{{control:{control},value}}=>Some(Change::{variant}({read})),").unwrap();
        writeln!(
            sync,
            "if let Some(i)=state.page_control({control}){{{apply}}}"
        )
        .unwrap();
    }
    if arms.is_empty() {
        return (String::new(), sync);
    }
    let variants = variants
        .iter()
        .map(|(name, ty)| format!("    /// Updated value for {name}.\n    {name}({ty}),"))
        .collect::<Vec<_>>()
        .join("\n");
    (format!("/// Edits proposed by controlled native form inputs.\n#[derive(Debug,Clone,PartialEq,Eq)]\npub enum Change{{\n{variants}\n}}\n/// Decode one user edit for this view.\npub fn edit(input:rustyui_canvas::Edit<'_>)->Option<Change>{{match input{{{arms}_=>None}}}}\n"),sync)
}

/// Measure only the focused editor before drawing through any nested clip or media painter.
pub(super) fn measure(nodes: &[BoxDef]) -> String {
    let mut code = String::new();
    for (source, n) in nodes.iter().filter(|n| n.control.is_some()).enumerate() {
        if n.input
            .as_ref()
            .is_some_and(|f| matches!(f.input, Input::Text { .. }))
        {
            writeln!(
                code,
                "state.layout_text_input(&PAGE,{source},{},p)?;",
                n.size
            )
            .unwrap();
        }
    }
    code
}
