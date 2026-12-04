//! Parse the strict component grammar and validate each attribute at its HTML source range.
use roxmltree::{Document, Node};
use std::path::Path;

use crate::{
    binding, cascade,
    css_value::Style,
    diagnostic::Diagnostic,
    model::{Child, Component, Prop, Widget},
    stylesheet::Rule,
};

const ROOT_STYLE: &[&str] = &[
    "width",
    "padding",
    "gap",
    "background-color",
    "border-radius",
];
const TEXT_STYLE: &[&str] = &["color", "font-size"];

/// Validate the entire document before exposing a component to the emitter.
pub(crate) fn parse(path: &Path, source: &str, rules: &[Rule]) -> Result<Component, Diagnostic> {
    let doc = Document::parse(source).map_err(|e| {
        Diagnostic::new(
            path,
            e.pos().row as usize,
            e.pos().col as usize,
            e.to_string(),
        )
    })?;
    let root = doc.root_element();
    let error = |node: Node<'_, '_>, message: String| {
        Diagnostic::at(path, source, node.range().start, message)
    };
    for node in doc.descendants() {
        if node.is_pi() || node.namespaces().len() != 0 {
            return Err(error(
                node,
                "processing instructions and XML namespaces are unsupported".into(),
            ));
        }
    }
    if !root.has_tag_name("article") {
        return Err(error(root, "expected an <article> component root".into()));
    }
    attributes(root, &["class"], path, source)?;
    let mut card = Component {
        style: style(root, rules, ROOT_STYLE, path, source)?,
        ..Default::default()
    };
    for node in root.children() {
        if node.is_comment() || node.is_text() && node.text().unwrap_or("").trim().is_empty() {
            continue;
        }
        if !node.is_element() {
            return Err(error(node, "expected an element inside <article>".into()));
        }
        let tag = node.tag_name().name();
        let (attrs, styles): (&[&str], &[&str]) = match tag {
            "img" => (
                &["class", "src", "alt", "data-if"],
                &["width", "height", "border-radius"],
            ),
            "p" => (&["class", "data-if"], TEXT_STYLE),
            "progress" => (
                &["class", "value", "max", "data-if"],
                &["width", "height", "accent-color"],
            ),
            "button" => (
                &["class", "data-on-click", "data-if"],
                &["color", "font-size", "background-color"],
            ),
            _ => return Err(error(node, format!("unsupported element <{tag}>"))),
        };
        attributes(node, attrs, path, source)?;
        let style = style(node, rules, styles, path, source)?;
        let attr = |key| {
            node.attribute(key)
                .ok_or_else(|| error(node, format!("<{tag}> requires '{key}'")))
        };
        let at = |key: &str, message| {
            let byte = node
                .attribute_node(key)
                .map_or(node.range().start, |a| a.range().start);
            Diagnostic::at(path, source, byte, message)
        };
        let condition = node
            .attribute("data-if")
            .map(|s| binding::register(&mut card, s, Prop::Flag))
            .transpose()
            .map_err(|e| at("data-if", e))?;
        let widget = match tag {
            "img" => {
                empty(node).map_err(|e| error(node, e))?;
                for key in ["width", "height"] {
                    if !style.contains_key(key) {
                        return Err(error(node, format!("<img> requires CSS '{key}'")));
                    }
                }
                Widget::Image {
                    field: binding::field(&mut card, attr("src")?, Prop::Image)
                        .map_err(|e| at("src", e))?,
                    alt: binding::caption(&mut card, attr("alt")?).map_err(|e| at("alt", e))?,
                }
            }
            "progress" => {
                empty(node).map_err(|e| error(node, e))?;
                if attr("max")? != "100" {
                    return Err(at("max", "progress requires max=\"100\"".into()));
                }
                Widget::Progress(
                    binding::field(&mut card, attr("value")?, Prop::Percent)
                        .map_err(|e| at("value", e))?,
                )
            }
            "p" | "button" => {
                let mut children = node.children().filter(|n| !n.is_comment());
                let text = children
                    .next()
                    .filter(|n| n.is_text())
                    .ok_or_else(|| error(node, "expected text".into()))?;
                if children.next().is_some() {
                    return Err(error(node, "nested or mixed content is unsupported".into()));
                }
                let caption = binding::caption(&mut card, text.text().unwrap_or(""))
                    .map_err(|e| error(text, e))?;
                if tag == "p" {
                    Widget::Text(caption)
                } else {
                    let event = binding::variant(attr("data-on-click")?)
                        .map_err(|e| at("data-on-click", e))?;
                    card.events.insert(event.clone());
                    Widget::Button { caption, event }
                }
            }
            _ => unreachable!("tag was validated above"),
        };
        card.children.push(Child {
            style,
            widget,
            condition,
        });
    }
    Ok(card)
}

/// Reject undeclared attributes, including typos, at their own source location.
fn attributes(
    node: Node<'_, '_>,
    allowed: &[&str],
    path: &Path,
    src: &str,
) -> Result<(), Diagnostic> {
    for attr in node.attributes() {
        if attr.namespace().is_some() || !allowed.contains(&attr.name()) {
            return Err(Diagnostic::at(
                path,
                src,
                attr.range().start,
                format!("unsupported attribute '{}'", attr.name()),
            ));
        }
    }
    Ok(())
}

/// Attach class-resolution failures to the element that requests the class.
fn style(
    node: Node<'_, '_>,
    rules: &[Rule],
    allowed: &[&str],
    path: &Path,
    src: &str,
) -> Result<Style, Diagnostic> {
    cascade::resolve(rules, node.attribute("class").unwrap_or(""), allowed).map_err(|e| {
        let pos = node
            .attribute_node("class")
            .map_or(node.range().start, |a| a.range().start);
        Diagnostic::at(path, src, pos, e)
    })
}

/// Ensure that non-text widgets consume all authored child content.
fn empty(node: Node<'_, '_>) -> Result<(), String> {
    if node
        .children()
        .any(|n| !(n.is_comment() || n.is_text() && n.text().unwrap_or("").trim().is_empty()))
    {
        return Err(format!(
            "<{}> cannot contain children",
            node.tag_name().name()
        ));
    }
    Ok(())
}
