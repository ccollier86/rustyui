//! Load a kit or local component's declared interface, scoped stylesheet and single root.
use super::{
    markup::{self, Child, Element},
    props::{self, Parameter},
    styles::Theme,
};
use crate::Diagnostic;
use std::{collections::BTreeMap, path::Path};

pub(super) struct Definition {
    pub params: BTreeMap<String, Parameter>,
    pub root: Element,
    pub flags: BTreeMap<String, bool>,
    pub prefix: String,
    pub css: String,
}

/// Read one template when a view first instantiates its tag.
pub(super) fn load(
    path: &Path,
    source: &str,
    prefix: String,
    theme: &Theme,
) -> Result<Definition, Diagnostic> {
    let mut template = markup::parse(path, source)?;
    if template.tag != "template" {
        return Err(template
            .origin
            .error("component files start with <template>"));
    }
    let params = props::interface(
        &template.attrs.remove("props").unwrap_or_default(),
        &template.origin,
    )?;
    let flags = super::local_state::parse(
        &template.attrs.remove("state").unwrap_or_default(),
        &params,
        &template.origin,
    )?;
    if theme.responsive && !flags.is_empty() {
        return Err(template
            .origin
            .error("component-local flags currently require a fixed-layout page"));
    }
    template.no_attributes()?;
    let css = match template.stylesheet()? {
        Some((css, at)) => theme.scoped(&css, &at, &prefix)?,
        None => String::new(),
    };
    let mut root = None;
    for child in template.children {
        match child {
            Child::Text(t) if t.trim().is_empty() => (),
            Child::Element(e) if root.is_none() && e.tag != "slot" => root = Some(e),
            _ => {
                return Err(template
                    .origin
                    .error("a component requires one root element"))
            }
        }
    }
    Ok(Definition {
        root: root.ok_or_else(|| template.origin.error("missing component root"))?,
        params,
        flags,
        prefix,
        css,
    })
}
