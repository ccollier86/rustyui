//! Validate the standalone document, its browser viewport and its component stylesheet.
use crate::{
    screen_style::{self, Value},
    stylesheet::{parse_rules, Rule},
    Diagnostic,
};
use roxmltree::Node;
use std::path::Path;

pub(crate) const FLAGS_PREVIEW: &str = include_str!("components/flags-preview.js");
pub(crate) const TAB_PREVIEW: &str = include_str!("components/tabs-preview.js");
pub(crate) use crate::screen_viewport::viewport_css;

pub(crate) struct Parts<'a, 'i> {
    pub main: Node<'a, 'i>,
    pub title: &'a str,
    pub rules: Vec<Rule<Value>>,
    pub viewport: (i32, i32),
}

/// Read the logical viewport size in positive, bounded design pixels.
pub(crate) fn dimensions(value: &str) -> Option<(i32, i32)> {
    let (w, h) = value.split_once('x')?;
    let parse = |s: &str| s.parse::<i32>().ok().filter(|n| (1..=32767).contains(n));
    Some((parse(w)?, parse(h)?))
}

/// Require exactly one node of the requested kind among the direct children.
fn child<'a, 'i>(p: Node<'a, 'i>, name: &str) -> Result<Node<'a, 'i>, String> {
    let mut items = p.children().filter(|n| n.has_tag_name(name));
    let n = items.next().ok_or_else(|| format!("expected <{name}>"))?;
    if items.next().is_some() {
        return Err(format!("duplicate <{name}>"));
    }
    Ok(n)
}

/// Locate the sole native root and validate both supported style blocks at original offsets.
pub(crate) fn parts<'a, 'i>(
    path: &Path,
    source: &str,
    root: Node<'a, 'i>,
) -> Result<Parts<'a, 'i>, Diagnostic> {
    let err = |n: Node<'_, '_>, m: String| Diagnostic::at(path, source, n.range().start, m);
    if !root.has_tag_name("html") {
        return Err(err(root, "expected an HTML document".into()));
    }
    for n in root.descendants() {
        if n.is_pi() || n.namespaces().len() != 0 {
            return Err(err(
                n,
                "processing instructions and namespaces are unsupported".into(),
            ));
        }
    }
    for n in root.children().filter(|n| n.is_element()) {
        if !matches!(n.tag_name().name(), "head" | "body") {
            return Err(err(n, "expected head or body".into()));
        }
    }
    let head = child(root, "head").map_err(|e| err(root, e))?;
    let body = child(root, "body").map_err(|e| err(root, e))?;
    for (n, allowed) in [(root, &["lang"][..]), (head, &[][..]), (body, &[][..])] {
        if let Some(a) = n.attributes().find(|a| !allowed.contains(&a.name())) {
            return Err(err(
                n,
                format!("unsupported document attribute '{}'", a.name()),
            ));
        }
    }
    let main = child(body, "main").map_err(|e| err(body, e))?;
    if body.children().any(|n| {
        n.is_element() && n != main || n.is_text() && !n.text().unwrap_or("").trim().is_empty()
    }) {
        return Err(err(body, "expected a single main screen".into()));
    }
    let mut style = None;
    let mut viewport = None;
    for n in head.children().filter(|n| n.is_element()) {
        if n.children().any(|c| c.is_element()) {
            return Err(err(
                n,
                "nested content in the document head is unsupported".into(),
            ));
        }
        let allowed: &[&str] = match n.tag_name().name() {
            "meta" => &["charset", "name", "content"],
            "script" => &["data-rustyui"],
            "style" => &["data-viewport", "data-ui"],
            _ => &[],
        };
        if let Some(a) = n.attributes().find(|a| !allowed.contains(&a.name())) {
            return Err(err(n, format!("unsupported head attribute '{}'", a.name())));
        }
        match n.tag_name().name() {
            "title" => (),
            "script"
                if (n.attribute("data-rustyui") == Some("tabs")
                    && n.text() == Some(TAB_PREVIEW))
                    || (n.attribute("data-rustyui") == Some("flags")
                        && n.text() == Some(FLAGS_PREVIEW)) => {}
            "meta"
                if n.attribute("charset") == Some("utf-8")
                    || n.attribute("name") == Some("viewport") => {}
            "style" if n.attribute("data-ui") == Some("true") && style.is_none() => {
                let range = n.children().find(|t| t.is_text()).map(|t| t.range());
                style = Some(if let Some(r) = range {
                    parse_rules(
                        path,
                        source,
                        r.start,
                        &source[r],
                        screen_style::value,
                        crate::stylesheet::BACKGROUND,
                    )?
                } else {
                    vec![]
                });
            }
            "style" if n.attribute("data-viewport").is_some() && viewport.is_none() => {
                let (w, h) = dimensions(n.attribute("data-viewport").unwrap_or(""))
                    .ok_or_else(|| err(n, "expected a viewport such as 1280x720".into()))?;
                if !crate::screen_viewport::accepts(n.text().unwrap_or(""), w, h, main) {
                    return Err(err(
                        n,
                        "unsupported viewport stylesheet; use the documented fit-to-window shell"
                            .into(),
                    ));
                }
                viewport = Some((w, h));
            }
            _ => {
                return Err(err(
                    n,
                    format!(
                        "unsupported or duplicate head element <{}>",
                        n.tag_name().name()
                    ),
                ))
            }
        }
    }
    Ok(Parts {
        title: head
            .children()
            .find(|n| n.has_tag_name("title"))
            .and_then(|n| n.text())
            .unwrap_or("RustyUI"),
        main,
        rules: style.ok_or_else(|| err(head, "missing data-ui stylesheet".into()))?,
        viewport: viewport.ok_or_else(|| err(head, "missing viewport stylesheet".into()))?,
    })
}
