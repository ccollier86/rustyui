//! Read component markup into owned nodes that retain authoring locations through expansion.
use crate::Diagnostic;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    rc::Rc,
};

#[derive(Clone, Debug)]
pub(super) struct Origin {
    pub path: Rc<PathBuf>,
    pub line: usize,
    pub col: usize,
}
impl Origin {
    /// Construct a diagnostic pointing to the original file even after a component is projected.
    pub fn error(&self, msg: impl Into<String>) -> Diagnostic {
        Diagnostic::new(&self.path, self.line, self.col, msg)
    }
}

#[derive(Clone)]
pub(super) enum Child {
    Text(String),
    BoundText(String, Origin),
    Element(Element),
}

#[derive(Clone)]
pub(super) struct Element {
    pub tag: String,
    pub attrs: BTreeMap<String, String>,
    pub children: Vec<Child>,
    pub origin: Origin,
}
impl Element {
    /// Check if this expanded subtree needs behavior supplied by a browser preview.
    pub fn has_attr(&self, key: &str, value: Option<&str>) -> bool {
        self.attrs
            .get(key)
            .is_some_and(|v| value.is_none_or(|needle| v == needle))
            || self
                .children
                .iter()
                .any(|c| matches!(c, Child::Element(e) if e.has_attr(key, value)))
    }
    /// Consume a required attribute and report the element that omitted it.
    pub fn require(&mut self, key: &str) -> Result<String, Diagnostic> {
        self.attrs.remove(key).ok_or_else(|| {
            self.origin
                .error(format!("<{}> requires '{key}'", self.tag))
        })
    }
    /// Reject unsupported attributes where a declaration has a closed interface.
    pub fn no_attributes(&self) -> Result<(), Diagnostic> {
        match self.attrs.keys().next() {
            Some(k) => Err(self
                .origin
                .error(format!("unknown attribute '{k}' on <{}>", self.tag))),
            None => Ok(()),
        }
    }
    /// Remove a single optional embedded style block, keeping its original text location.
    pub fn stylesheet(&mut self) -> Result<Option<(String, Origin)>, Diagnostic> {
        let mut found = None;
        let mut kept = Vec::new();
        for child in std::mem::take(&mut self.children) {
            match child {
                Child::Element(e) if e.tag == "style" => {
                    e.no_attributes()?;
                    if found.is_some() {
                        return Err(e.origin.error("duplicate component stylesheet"));
                    }
                    let mut css = String::new();
                    for part in e.children {
                        match part {
                            Child::Text(s) => css.push_str(&s),
                            Child::BoundText(_, at) => {
                                return Err(at.error("a stylesheet requires literal CSS"))
                            }
                            Child::Element(n) => {
                                return Err(n.origin.error("markup inside a stylesheet"))
                            }
                        }
                    }
                    let mut origin = e.origin;
                    origin.col += "<style>".len();
                    found = Some((css, origin));
                }
                other => kept.push(other),
            }
        }
        self.children = kept;
        Ok(found)
    }
}

/// Parse one well-formed authoring root. The standalone screen compiler still accepts full documents.
pub(super) fn parse(path: &Path, source: &str) -> Result<Element, Diagnostic> {
    let doc = roxmltree::Document::parse(source).map_err(|e| {
        Diagnostic::new(
            path,
            e.pos().row as usize,
            e.pos().col as usize,
            e.to_string(),
        )
    })?;
    read(doc.root_element(), &Rc::new(path.to_owned()), 0)
}

/// Retain text, source location and attributes, rejecting namespaces and excessive input depth.
fn read(
    n: roxmltree::Node<'_, '_>,
    path: &Rc<PathBuf>,
    depth: usize,
) -> Result<Element, Diagnostic> {
    let pos = n.document().text_pos_at(n.range().start);
    let origin = Origin {
        path: path.clone(),
        line: pos.row as usize,
        col: pos.col as usize,
    };
    if depth > 128 {
        return Err(origin.error("component markup exceeds 128 levels"));
    }
    let svg_namespace = n.tag_name().namespace() == Some("http://www.w3.org/2000/svg")
        && n.ancestors()
            .any(|a| a.is_element() && a.tag_name().name() == "svg")
        && n.namespaces()
            .all(|ns| ns.uri() == "http://www.w3.org/2000/svg")
        && n.attributes().all(|attr| attr.namespace().is_none());
    if n.namespaces().len() != 0 && !svg_namespace {
        return Err(origin.error("namespaces are unsupported"));
    }
    let mut children = Vec::new();
    for c in n.children() {
        if c.is_element() {
            children.push(Child::Element(read(c, path, depth + 1)?));
        } else if c.is_text() {
            children.push(Child::Text(c.text().unwrap_or_default().to_owned()));
        } else if c.is_pi() {
            return Err(origin.error("processing instructions are unsupported"));
        }
    }
    Ok(Element {
        tag: n.tag_name().name().to_owned(),
        attrs: n
            .attributes()
            .map(|a| (a.name().to_owned(), a.value().to_owned()))
            .collect(),
        children,
        origin,
    })
}
