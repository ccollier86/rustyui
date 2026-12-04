//! Generate a fixed page's typed edit enum and optional adapter to application model fields.
use crate::binding;
use std::{collections::BTreeMap, fmt::Write};

/// Native controls that can update application-owned fields in this page.
#[derive(Default)]
pub(crate) struct Sites {
    pub ranges: Vec<(usize, String)>,
    pub panels: Vec<(String, String)>,
}

impl Sites {
    /// Emit reconciliation after control availability is known and before painting the active layer.
    pub fn sync(&self) -> String {
        if self.panels.is_empty() {
            return String::new();
        }
        let fields = self
            .panels
            .iter()
            .map(|(id, name)| format!("({id:?}, props.{})", binding::rust_name(name)))
            .collect::<Vec<_>>();
        format!("    state.sync_open(&PAGE, &[{}])?;\n", fields.join(", "))
    }

    /// Map native control identities to typed changes and generate compile-time checked write targets.
    pub fn emit(&self, borrowed: bool) -> String {
        let mut fields = BTreeMap::new();
        let mut edits = String::new();
        for (index, field) in &self.ranges {
            let variant = binding::variant(field).expect("validated range field");
            fields.insert(field, (variant.clone(), "i32"));
            writeln!(edits, "        rustyui_canvas::Edit::Range {{ control: {index}, value }} => Some(Change::{variant}(value)),").unwrap();
        }
        for (id, field) in &self.panels {
            let variant = binding::variant(field).expect("validated panel field");
            fields.insert(field, (variant.clone(), "bool"));
            writeln!(edits, "        rustyui_canvas::Edit::Open {{ panel: {id:?}, open }} => Some(Change::{variant}(open)),").unwrap();
        }
        if fields.is_empty() {
            return String::new();
        }
        let names = fields
            .keys()
            .map(|name| binding::rust_name(name))
            .collect::<Vec<_>>()
            .join(", ");
        let mut owned = String::new();
        let mut variants = String::new();
        let mut targets = String::new();
        let mut apply = String::new();
        for (raw, (variant, ty)) in fields {
            let field = binding::rust_name(raw);
            writeln!(
                owned,
                "    /// Current value for {raw}.\n    pub {field}: {ty},"
            )
            .unwrap();
            writeln!(
                variants,
                "    /// Proposed value for {raw}.\n    {variant}({ty}),"
            )
            .unwrap();
            writeln!(
                targets,
                "    /// Writable application field for {raw}.\n    pub {field}: &'a mut {ty},"
            )
            .unwrap();
            writeln!(
                apply,
                "            Change::{variant}(value) => set(targets.{field}, value),"
            )
            .unwrap();
        }
        let props = if borrowed { "Props<'a>" } else { "Props" };
        let mut out = format!("/// Edits from controls bound to the application.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Change {{\n{variants}}}\n");
        writeln!(out, "/// Decode one native edit for this page.\npub fn edit(input: rustyui_canvas::Edit) -> Option<Change> {{\n    match input {{\n{edits}        _ => None,\n    }}\n}}").unwrap();
        if !self.ranges.is_empty() {
            out.push_str("/// Decode a numeric control edit by index.\npub fn change(index: usize, value: i32) -> Option<Change> { edit(rustyui_canvas::Edit::Range { control: index, value }) }\n");
        }
        out.push_str(&format!(
            include_str!("screen_model.rs.in"),
            props = props,
            targets = targets,
            names = names,
            owned = owned,
            apply = apply
        ));
        out
    }
}
