//! Expand reachable component instances, project caller-owned slots and merge host attributes.
use super::{
    definition::{self, Definition},
    markup::{Child, Element},
    props::{Kind, Value},
    scope::Scope,
    styles::Theme,
};
use crate::Diagnostic;
use std::{collections::BTreeMap, path::PathBuf, rc::Rc};

pub(crate) type Sources = BTreeMap<String, (PathBuf, String)>;
pub(super) struct Expansion<'a> {
    sources: &'a Sources,
    theme: &'a Theme,
    loaded: BTreeMap<String, Rc<Definition>>,
    active: Vec<String>,
    serial: usize,
    next_flag: usize,
    row_depth: usize,
    count: usize,
}
impl<'a> Expansion<'a> {
    /// Start a clean instance namespace for this view.
    pub fn new(sources: &'a Sources, theme: &'a Theme) -> Self {
        Self {
            sources,
            theme,
            loaded: BTreeMap::new(),
            active: Vec::new(),
            serial: 0,
            next_flag: 0,
            row_depth: 0,
            count: 0,
        }
    }
    /// Allocate the declarations owned by the page itself before expanding its children.
    pub fn page_flags(&mut self, flags: &BTreeMap<String, bool>, scope: &mut Scope) {
        super::local_state::mount(flags, &mut self.next_flag, &mut scope.page_flags, 0);
    }
    /// Return one copy of each reached component stylesheet in deterministic order.
    pub fn styles(&self) -> String {
        self.loaded.values().map(|d| d.css.as_str()).collect()
    }
    /// Expand one element in its owning scope, optionally replacing a slot with several siblings.
    pub fn element(&mut self, mut e: Element, scope: &mut Scope) -> Result<Vec<Child>, Diagnostic> {
        self.count += 1;
        if self.count > 100_000 {
            return Err(e.origin.error("expanded view exceeds 100000 elements"));
        }
        if let Some(each) = e.attrs.remove("each") {
            let at = e.origin.clone();
            if !self.theme.responsive || matches!(e.tag.as_str(), "main" | "slot") {
                return Err(at.error("each requires a child element of a responsive page"));
            }
            let decl =
                crate::each::Each::parse(&each, &e.require("key")?).map_err(|e| at.error(e))?;
            let list = match scope.argument(&format!("{{{}}}", decl.list), Kind::Rows, &at)? {
                Value::Binding(name) => name,
                _ => return Err(at.error("each needs a bound collection")),
            };
            scope.row_aliases.push(decl.alias.clone());
            let previous_row = self.row_depth;
            let virtual_mode = e.attrs.remove("virtual");
            self.row_depth += 1;
            let expanded = self.element(e, scope);
            self.row_depth = previous_row;
            scope.row_aliases.pop();
            let mut expanded = expanded?;
            let [Child::Element(root)] = expanded.as_mut_slice() else {
                return Err(at.error("each needs one component or element root"));
            };
            if root.attrs.contains_key("each") {
                return Err(at.error("nested each blocks are unsupported"));
            }
            if let Some(mode) = virtual_mode {
                root.attrs.insert("virtual".into(), mode);
            }
            root.attrs
                .insert("each".into(), format!("{list} as {}", decl.alias));
            root.attrs
                .insert("key".into(), format!("{}.{}", decl.alias, decl.key));
            return Ok(expanded);
        }
        if e.attrs.contains_key("key") {
            return Err(e.origin.error("key belongs on an element with each"));
        }
        if e.tag == "slot" {
            if scope.args.is_none() {
                return Err(e.origin.error("slots belong inside component templates"));
            }
            let name = e.attrs.remove("name").unwrap_or_default();
            e.no_attributes()?;
            if let Some(content) = scope.slots.remove(&name) {
                return Ok(content);
            }
            return self.children(e.children, scope);
        }
        if e.tag.contains('-') {
            return self.instance(e, scope).map(|n| vec![Child::Element(n)]);
        }
        if self.theme.responsive && matches!(e.tag.as_str(), "icon" | "svg") {
            if e.tag == "icon" {
                e = super::svg_asset::load(e)?;
            } else {
                super::svg_asset::validate(&e)?;
            }
            scope.native(&mut e, self.theme)?;
            return Ok(vec![Child::Element(e)]);
        }
        let text_leaf = matches!(e.tag.as_str(), "p" | "h1" | "h2" | "span")
            || (self.theme.responsive && e.tag == "button");
        if text_leaf && !e.attrs.contains_key("data-text") {
            if let [Child::Text(t)] = e.children.as_slice() {
                if super::props::reference(t.trim(), &e.origin)?.is_some() {
                    e.attrs.insert("data-text".into(), t.trim().into());
                    e.children.clear();
                }
            }
        }
        e.children = self.children(std::mem::take(&mut e.children), scope)?;
        let projected = if let Some((key, at)) = e.children.iter().find_map(|c| match c {
            Child::BoundText(key, at) => Some((key.clone(), at)),
            _ => None,
        }) {
            if !text_leaf
                || e.children
                    .iter()
                    .filter(|c| !matches!(c, Child::Text(t) if t.trim().is_empty()))
                    .count()
                    != 1
            {
                return Err(
                    at.error("a projected {field} must be the whole content of one text element")
                );
            }
            if let Some(raw) = e.attrs.get("data-text") {
                if !matches!(scope.argument(raw, Kind::Text, at)?, Value::Missing) {
                    return Err(
                        at.error("choose one binding for this label: its text prop or its slot")
                    );
                }
            }
            e.children.clear();
            Some(key)
        } else {
            None
        };
        scope.native(&mut e, self.theme)?;
        if let Some(key) = projected {
            e.attrs.insert("data-text".into(), key);
        }
        Ok(vec![Child::Element(e)])
    }
    /// Expand siblings in order and keep literal text in its original position.
    fn children(
        &mut self,
        children: Vec<Child>,
        scope: &mut Scope,
    ) -> Result<Vec<Child>, Diagnostic> {
        let mut result = Vec::new();
        for child in children {
            match child {
                Child::Element(e) => result.extend(self.element(e, scope)?),
                text => result.push(text),
            }
        }
        Ok(result)
    }
    /// Validate props, instantiate a private template, and graft caller attributes onto its root.
    fn instance(&mut self, mut call: Element, caller: &mut Scope) -> Result<Element, Diagnostic> {
        let name = call.tag.clone();
        let def = if let Some(d) = self.loaded.get(&name) {
            d.clone()
        } else {
            let (path, source) = self.sources.get(&name).ok_or_else(|| {
                call.origin.error(format!(
                    "unknown component <{name}>; add it to components/ or register its kit"
                ))
            })?;
            let prefix = format!("rui-c{}-", self.loaded.len());
            let d = Rc::new(definition::load(path, source, prefix, self.theme)?);
            self.loaded.insert(name.clone(), d.clone());
            d
        };
        if let Some(key) = call.attrs.keys().find(|key| {
            !def.params.contains_key(*key)
                && !matches!(key.as_str(), "id" | "class" | "style" | "aria-label")
        }) {
            let names = def
                .params
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(call.origin.error(format!(
                "unknown attribute '{key}' on <{name}>; declared props: {names}"
            )));
        }
        let mut args = BTreeMap::new();
        for (key, p) in &def.params {
            let value = match call.attrs.remove(key) {
                Some(raw) => caller.argument(&raw, p.kind, &call.origin)?,
                None => Value::Missing,
            };
            if !p.optional && matches!(value, Value::Missing) {
                return Err(call.origin.error(format!("<{name}> requires prop '{key}'")));
            }
            if let Value::Literal(v) = &value {
                if !p.choices.is_empty() && !p.choices.contains(v) {
                    return Err(call.origin.error(format!(
                        "invalid {key}='{v}' on <{name}>; expected {}",
                        p.choices.join(" or ")
                    )));
                }
            }
            args.insert(key.clone(), (p.kind, value));
        }
        let outer_id = call.attrs.remove("id").map(|v| caller.id(&v));
        let class = call
            .attrs
            .remove("class")
            .map(|s| caller.classes(&s, &call.origin))
            .transpose()?;
        let style = call
            .attrs
            .remove("style")
            .map(|s| self.theme.inline(&s, &call.origin))
            .transpose()?;
        let aria = call.attrs.remove("aria-label");
        call.no_attributes()?;
        let mut slots: BTreeMap<String, Vec<Child>> = BTreeMap::new();
        for child in call.children {
            match child {
                Child::Text(t) if t.trim().is_empty() => (),
                Child::Text(t) => {
                    let projected = if super::props::reference(t.trim(), &call.origin)?.is_some() {
                        match caller.argument(t.trim(), Kind::Text, &call.origin)? {
                            Value::Binding(key) => Child::BoundText(key, call.origin.clone()),
                            Value::Literal(text) => Child::Text(text),
                            Value::Local(_) => {
                                return Err(call
                                    .origin
                                    .error("a boolean flag cannot supply slot text"))
                            }
                            Value::Missing => continue,
                        }
                    } else {
                        Child::Text(t)
                    };
                    slots.entry(String::new()).or_default().push(projected);
                }
                bound @ Child::BoundText(..) => slots.entry(String::new()).or_default().push(bound),
                Child::Element(mut e) => {
                    let slot = e.attrs.remove("slot").unwrap_or_default();
                    let expanded = self.element(e, caller)?;
                    if !expanded.is_empty() {
                        slots.entry(slot).or_default().extend(expanded);
                    }
                }
            }
        }
        if self.active.contains(&name) || self.active.len() >= 64 {
            return Err(call.origin.error(format!(
                "recursive or excessively nested component: {} -> {name}",
                self.active.join(" -> ")
            )));
        }
        self.serial += 1;
        super::local_state::mount(&def.flags, &mut self.next_flag, &mut args, self.row_depth);
        let mut scope = Scope {
            page_flags: Default::default(),
            row_aliases: Vec::new(),
            args: Some(args),
            classes: def.prefix.clone(),
            ids: format!("rui-i{}-", self.serial),
            root_id: def.root.attrs.get("id").cloned().zip(outer_id.clone()),
            slots,
        };
        self.active.push(name.clone());
        let expanded = self.element(def.root.clone(), &mut scope)?;
        self.active.pop();
        if let Some(slot) = scope.slots.keys().next() {
            return Err(call.origin.error(format!(
                "<{name}> has no slot for '{}'",
                if slot.is_empty() { "default" } else { slot }
            )));
        }
        let Some(Child::Element(mut root)) = expanded.into_iter().next() else {
            return Err(call.origin.error("expected component root"));
        };
        if let Some(id) = outer_id {
            root.attrs.insert("id".into(), id);
        }
        if let Some(label) = aria {
            root.attrs.insert("aria-label".into(), label);
        }
        for (key, val, separator) in [("class", class, " "), ("style", style, ";")] {
            if let Some(v) = val {
                let old = root.attrs.entry(key.into()).or_default();
                if !old.is_empty() {
                    old.push_str(separator);
                }
                old.push_str(&v);
            }
        }
        Ok(root)
    }
}
