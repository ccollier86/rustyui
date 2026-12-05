//! Serialize expanded markup as a standalone browser document with source origins for native diagnostics.
use super::markup::{Child, Element, Origin};
use crate::{screen_document, Diagnostic};
use std::fmt::Write;

pub(super) struct Preview {
    pub html: String,
    starts: Vec<(usize, Origin)>,
}

/// Escape literals before they enter browser text or double-quoted attributes.
fn escaped(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

impl Preview {
    /// Assemble the exact browser document passed to the native compiler.
    pub fn document(
        root: &Element,
        title: &str,
        size: (i32, i32),
        css: &str,
        responsive: bool,
    ) -> Self {
        let (w, h) = size;
        let shell = if responsive {
            let mut shell = crate::responsive::SHELL.to_owned();
            if root.has_attr("data-region", None) {
                shell.push_str("surface:has(>button[data-region]){position:relative;overflow:hidden}button[data-region]{position:absolute;display:none}button[data-region][data-preview-key]:not([hidden]){display:block}");
            }
            shell
        } else {
            screen_document::viewport_css(w, h)
        };
        let title = escaped(title);
        let mut tabs = if root.has_attr("role", Some("tablist")) {
            format!(
                "<script data-rustyui=\"tabs\">{}</script>\n",
                screen_document::TAB_PREVIEW
            )
        } else {
            String::new()
        };
        if ["data-rui-toggle", "data-rui-if", "data-rui-disabled"]
            .iter()
            .any(|attr| root.has_attr(attr, None))
        {
            writeln!(
                tabs,
                "<script data-rustyui=\"flags\">{}</script>",
                screen_document::FLAGS_PREVIEW
            )
            .unwrap();
        }
        let html = format!(
            r#"<!-- Standalone RustyUI preview generated from the authored view. -->
<!DOCTYPE html>
<html lang="en"><head>
<meta charset="utf-8"/><meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>{title}</title>
<style data-viewport="{w}x{h}">
{shell}
</style>
<style data-ui="true">
{css}</style>
{tabs}</head><body>
"#
        );
        let mut out = Self {
            html,
            starts: Vec::new(),
        };
        out.element(root);
        out.html.push_str("\n</body></html>\n");
        out
    }
    /// Serialize an element and retain the authoring site of its opening tag.
    fn element(&mut self, e: &Element) {
        self.starts.push((self.html.len(), e.origin.clone()));
        write!(self.html, "<{}", e.tag).unwrap();
        for (k, v) in &e.attrs {
            write!(self.html, " {k}=\"{}\"", escaped(v)).unwrap();
        }
        if matches!(e.tag.as_str(), "input" | "img") && e.children.is_empty() {
            self.html.push_str("/>");
            return;
        }
        self.html.push('>');
        for c in &e.children {
            match c {
                Child::Element(n) => self.element(n),
                Child::Text(t) => self.html.push_str(&escaped(t)),
                Child::BoundText(..) => {
                    unreachable!("text projections are resolved by their receiving label")
                }
            }
        }
        write!(self.html, "</{}>", e.tag).unwrap();
    }
    /// Translate errors in generated elements back to the component or view that owns them.
    pub fn locate(&self, e: Diagnostic) -> Diagnostic {
        let (line, col) = e.position();
        let start = self
            .html
            .split_inclusive('\n')
            .take(line.saturating_sub(1))
            .map(str::len)
            .sum::<usize>();
        let offset = start
            + self.html[start..]
                .chars()
                .take(col.saturating_sub(1))
                .map(char::len_utf8)
                .sum::<usize>();
        let i = self.starts.partition_point(|(p, _)| *p <= offset);
        match i.checked_sub(1) {
            Some(i) => self.starts[i].1.error(e.message()),
            None => e,
        }
    }
}
