//! Derive a typed navigation destination for each compiled view and its optional record key.
use super::Result;
use std::{collections::BTreeMap, fmt::Write};

#[derive(Default)]
pub(super) struct Routes(BTreeMap<String, (String, Option<String>)>);
impl Routes {
    /// Register the view path and its optional validated u64 payload.
    pub fn add(&mut self, key: &str, source: &str) -> Result<()> {
        let name = key.strip_prefix("pages/").ok_or("invalid page module")?;
        let mut variant = String::new();
        for word in name.split(['/', '_']).filter(|s| !s.is_empty()) {
            variant.push_str(&word[..1].to_ascii_uppercase());
            variant.push_str(&word[1..]);
        }
        if variant == "Self" {
            return Err(format!("'{name}' creates a reserved route name").into());
        }
        let module = name
            .split('/')
            .map(crate::binding::rust_name)
            .collect::<Vec<_>>()
            .join("::");
        let param = roxmltree::Document::parse(source).ok().and_then(|doc| {
            doc.root_element()
                .attribute("route-param")
                .map(crate::binding::rust_name)
        });
        if self.0.insert(variant.clone(), (module, param)).is_some() {
            return Err(format!("'{name}' creates duplicate route variant {variant}").into());
        }
        Ok(())
    }
    /// Emit one enum and an exhaustive native page lookup with no run-time name matching.
    pub fn emit(&self) -> String {
        let mut out=String::from("/// Typed destinations derived from the application's views.\n#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum Route {\n");
        let mut arms = String::new();
        for (variant, (module, param)) in &self.0 {
            writeln!(
                out,
                "/// Navigate to {module}.\n{variant}{},",
                param.as_ref().map_or(String::new(), |p| format!(
                    "{{ /// Application record identity.\n{p}:u64 }}"
                ))
            )
            .unwrap();
            writeln!(
                arms,
                "Self::{variant}{} => &{module}::PAGE,",
                if param.is_some() { "{..}" } else { "" }
            )
            .unwrap();
        }
        writeln!(out,"}}\nimpl __rustyui_canvas::Destination for Route {{\n/// Resolve this destination to its compiled page.\nfn page(&self)-> &'static __rustyui_canvas::Page<'static> {{match self {{ {arms} }} }}\n}}").unwrap();
        out
    }
}
