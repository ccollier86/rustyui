//! Map nested view files to deterministic Rust module names and include paths.
use super::Result;
use std::{collections::BTreeMap, path::Path};
#[derive(Default)]
pub(super) struct Module {
    view: bool,
    children: BTreeMap<String, Module>,
}
impl Module {
    /// Validate the module hierarchy and detect a same-named view and directory.
    pub(super) fn insert(&mut self, path: &Path) -> Result<String> {
        let raw = path.with_extension("");
        let mut node = self;
        let mut parts = Vec::new();
        for c in raw.iter() {
            let name = c.to_str().ok_or("view names must be UTF-8")?;
            if !name.starts_with(|c: char| c.is_ascii_lowercase())
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                || matches!(name, "self" | "crate" | "super")
            {
                return Err(format!(
                    "{}: view and directory names must be snake_case Rust module names",
                    path.display()
                )
                .into());
            }
            if node.view {
                return Err(format!(
                    "{}: a directory and view share a module name",
                    path.display()
                )
                .into());
            }
            node = node.children.entry(name.into()).or_default();
            parts.push(name);
        }
        if !node.children.is_empty() || node.view {
            return Err(format!("{}: duplicate view module", path.display()).into());
        }
        node.view = true;
        Ok(format!("pages/{}", parts.join("/")))
    }
    /// Emit nested module declarations with relocatable includes for the current build.
    pub(super) fn emit(&self, prefix: &str) -> String {
        let mut s = String::new();
        if prefix.is_empty() {
            s.push_str("// Generated RustyUI application views.\n");
        }
        for (name, node) in &self.children {
            let rust = crate::binding::rust_name(name);
            s.push_str(&format!(
                "/// Compiled {name} view module.\npub mod {rust} {{\nuse super::__rustyui_canvas;\n"
            ));
            if node.view {
                s.push_str("use __rustyui_canvas as rustyui_canvas;\n");
                s.push_str(&format!(
                    "include!(concat!(env!(\"OUT_DIR\"), \"/rustyui/pages/{prefix}{name}.rs\"));\n"
                ));
            } else {
                s.push_str(&node.emit(&format!("{prefix}{name}/")));
            }
            s.push_str("}\n");
        }
        s
    }
}
