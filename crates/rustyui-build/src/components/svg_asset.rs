//! Load local icon artwork relative to its author and inline it into both native input and browser previews.
use super::markup::{self, Child, Element};
use crate::Diagnostic;
use std::path::Path;

/// Replace an empty icon reference with the artwork and retain its use-site sizing and bindings.
pub(super) fn load(mut usage: Element) -> Result<Element, Diagnostic> {
    if usage
        .children
        .iter()
        .any(|c| !matches!(c, Child::Text(t) if t.trim().is_empty()))
    {
        return Err(usage.origin.error("icon with src must be empty"));
    }
    let src = usage.require("src")?;
    let rel = Path::new(&src);
    if rel.is_absolute()
        || src.contains([':', '{', '}', '\n', '\r'])
        || rel.extension().and_then(|x| x.to_str()) != Some("svg")
    {
        return Err(usage
            .origin
            .error("icon src requires a literal relative .svg path"));
    }
    let path = usage.origin.path.with_file_name(rel);
    let source = std::fs::read_to_string(&path).map_err(|e| {
        usage
            .origin
            .error(format!("cannot read {}: {e}", path.display()))
    })?;
    println!("cargo::rerun-if-changed={}", path.display());
    let mut svg = markup::parse(&path, &source)?;
    if svg.tag != "svg" {
        return Err(svg.origin.error("icon file requires an svg root"));
    }
    // A file's classification and accessibility metadata belong to its standalone document.
    for name in ["class", "id", "aria-hidden", "role", "focusable"] {
        svg.attrs.remove(name);
    }
    for key in svg.attrs.keys() {
        if !matches!(
            key.as_str(),
            "width" | "height" | "viewBox" | "preserveAspectRatio"
        ) && !crate::svg_art::presentation(key)
        {
            return Err(svg
                .origin
                .error(format!("unsupported SVG asset attribute '{key}'")));
        }
    }
    validate(&svg)?;
    svg.origin = usage.origin.clone();
    for (key, value) in usage.attrs {
        if !matches!(
            key.as_str(),
            "id" | "class" | "style" | "aria-label" | "data-scales" | "data-if" | "hidden"
        ) {
            return Err(usage
                .origin
                .error(format!("unsupported icon attribute '{key}'")));
        }
        svg.attrs.insert(key, value);
    }
    Ok(svg)
}

/// Check drawable elements at their original source locations, before serializing the standalone preview.
pub(super) fn validate(node: &Element) -> Result<(), Diagnostic> {
    if node.tag == "svg" {
        let valid = node
            .attrs
            .get("viewBox")
            .and_then(|s| s.parse::<svgtypes::ViewBox>().ok())
            .is_some_and(|vb| {
                vb.w > 0.0 && vb.h > 0.0 && (vb.w / vb.h).is_finite() && vb.w / vb.h > 0.0
            });
        if !valid {
            return Err(node
                .origin
                .error("SVG requires a viewBox with a finite positive aspect ratio"));
        }
        if node.attrs.contains_key("transform") {
            return Err(node
                .origin
                .error("put SVG transforms on a child group or shape"));
        }
    }
    for (name, value) in &node.attrs {
        if node.tag != "svg" || crate::svg_art::presentation(name) {
            crate::svg_art::attribute(&node.tag, name, value).map_err(|e| node.origin.error(e))?;
        }
    }
    for child in &node.children {
        match child {
            Child::Text(t) if t.trim().is_empty() => (),
            Child::Element(e) if matches!(node.tag.as_str(), "svg" | "g") => {
                if !matches!(
                    e.tag.as_str(),
                    "g" | "path" | "circle" | "ellipse" | "rect" | "line" | "polygon" | "polyline"
                ) {
                    return Err(e
                        .origin
                        .error(format!("unsupported SVG element <{}>", e.tag)));
                }
                validate(e)?;
            }
            _ => return Err(node.origin.error("unexpected SVG shape content")),
        }
    }
    Ok(())
}
