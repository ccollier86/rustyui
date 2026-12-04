//! Generate a page's borrowed row types and properties from its collection bindings.
use super::{model_fields::Scalar, rows::Group, BoxDef};
use crate::binding;
use std::{collections::BTreeMap, fmt::Write};

pub(super) struct List {
    pub field: String,
    pub ty: String,
    pub key: String,
    pub fields: BTreeMap<String, Scalar>,
}
pub(super) struct Schema {
    pub lists: Vec<List>,
    pub fields: BTreeMap<String, Scalar>,
}
impl Schema {
    /// Merge uses of each collection and diagnose conflicting row keys or page property types before rustc.
    pub fn infer(nodes: &[BoxDef], groups: &[Group]) -> Result<Self, (usize, String)> {
        let mut lists = BTreeMap::new();
        for g in groups {
            let name = &g.decl.list;
            let key = binding::rust_name(&g.decl.key);
            let ty = binding::variant(name).map_err(|e| (g.start, e))?;
            let list = lists.entry(name.clone()).or_insert_with(|| List {
                field: binding::rust_name(name),
                ty,
                key: key.clone(),
                fields: BTreeMap::new(),
            });
            if list.key != key {
                return Err((
                    g.start,
                    format!("all uses of collection '{name}' must use the same key field"),
                ));
            }
        }
        let mut fields = BTreeMap::new();
        for (i, n) in nodes.iter().enumerate() {
            for (name, kind) in n
                .field
                .as_deref()
                .map(|f| (f, Scalar::Text))
                .into_iter()
                .chain(n.model.fields())
            {
                let (target, field) = if let Some((_, field)) = name.split_once('.') {
                    let list = lists
                        .get_mut(&groups[n.group.expect("row field owner")].decl.list)
                        .unwrap();
                    if field == list.key {
                        return Err((i, format!("field '{name}' is the stable key")));
                    }
                    (&mut list.fields, field)
                } else {
                    if lists.values().any(|l| l.field == name) {
                        return Err((
                            i,
                            format!("'{name}' is used as both collection and text or scalar"),
                        ));
                    }
                    (&mut fields, name)
                };
                if target
                    .insert(field.to_string(), kind)
                    .is_some_and(|old| old != kind)
                {
                    return Err((i, format!("conflicting types for '{name}'")));
                }
            }
        }
        Ok(Self {
            lists: lists.into_values().collect(),
            fields,
        })
    }
    /// Emit row traits for existing domain models and optional borrowed item structs for direct use.
    pub fn props(&self, out: &mut String) {
        for list in &self.lists {
            let List {
                ty, key, fields, ..
            } = list;
            let borrow = if !fields.values().any(|v| *v == Scalar::Text) {
                ""
            } else {
                "<'a>"
            };
            writeln!(out,"/// A model row in the {} collection.\npub trait {ty}Row {{\n    /// Stable application identity across insertion, removal and sorting.\n    fn {key}(&self) -> u64;",list.field).unwrap();
            for (f, kind) in fields {
                writeln!(
                    out,
                    "    /// Read the row's {f} value.\n    fn {f}(&self) -> {};",
                    kind.ty(false)
                )
                .unwrap();
            }
            writeln!(out,"}}\n/// Borrowed view values for apps that do not implement {ty}Row on their model.\n#[derive(Clone,Copy,Debug)]\npub struct {ty}Item{borrow} {{\n    /// Stable application identity.\n    pub {key}: u64,").unwrap();
            for (f, kind) in fields {
                writeln!(
                    out,
                    "    /// Model value for {f}.\n    pub {f}: {},",
                    kind.ty(true)
                )
                .unwrap();
            }
            let anonymous = borrow.replace("'a", "'_");
            writeln!(out,"}}\nimpl {ty}Row for {ty}Item{anonymous} {{\n    /// Read the application identity.\n    fn {key}(&self)->u64 {{ self.{key} }}").unwrap();
            for (f, kind) in fields {
                writeln!(
                    out,
                    "    /// Read the supplied value.\n    fn {f}(&self)->{} {{ self.{f} }}",
                    kind.ty(false)
                )
                .unwrap();
            }
            out.push_str("}\n");
        }
        let decl = self
            .lists
            .iter()
            .enumerate()
            .map(|(i, l)| {
                format!(
                    "R{i}: {}Row = {}Item{}",
                    l.ty,
                    l.ty,
                    if !l.fields.values().any(|v| *v == Scalar::Text) {
                        ""
                    } else {
                        "<'a>"
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(out,"/// Page values borrowed from your application for this paint.\npub struct Props<'a, {decl}> {{").unwrap();
        for (f, kind) in &self.fields {
            writeln!(
                out,
                "    /// Current value for {f}.\n    pub {f}: Option<{}>,",
                kind.ty(true)
            )
            .unwrap();
        }
        for (i, l) in self.lists.iter().enumerate() {
            writeln!(
                out,
                "    /// Rows in display order.\n    pub {}: &'a [R{i}],",
                l.field
            )
            .unwrap();
        }
        let (bounds, types) = self.generics();
        writeln!(out,"}}\nimpl<'a, {bounds}> Default for Props<'a, {types}> {{\n    /// Start with empty lists and authored text defaults.\n    fn default()->Self {{ Self {{").unwrap();
        for f in self.fields.keys() {
            writeln!(out, "        {f}:None,").unwrap();
        }
        for l in &self.lists {
            writeln!(out, "        {}:&[],", l.field).unwrap();
        }
        out.push_str("    } }\n}\n");
    }
    /// Format generic bounds and their corresponding type arguments for generated page functions.
    pub fn generics(&self) -> (String, String) {
        let bounds = self
            .lists
            .iter()
            .enumerate()
            .map(|(i, l)| format!("R{i}: {}Row", l.ty))
            .collect::<Vec<_>>()
            .join(", ");
        let types = (0..self.lists.len())
            .map(|i| format!("R{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        (bounds, types)
    }
}
