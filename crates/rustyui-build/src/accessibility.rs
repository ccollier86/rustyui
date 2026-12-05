//! Extract authored control names and emit the optional host accessibility traversal.
use roxmltree::Node;
use std::fmt::Write;

pub(crate) struct Name {
    label: String,
    binding: Option<String>,
}
impl Name {
    /// Prefer an explicit accessible name, otherwise collect the rendered label and its binding.
    pub fn read(n: Node<'_, '_>) -> Self {
        if let Some(s) = n.attribute("aria-label") {
            return Self {
                label: s.into(),
                binding: None,
            };
        }
        let label = n
            .descendants()
            .filter(Node::is_text)
            .filter_map(|text| {
                let parent = text.parent_element()?;
                if let (Some(prefix), Some(field), Some(suffix)) = (
                    parent.attribute("data-rui-prefix"),
                    parent.attribute("data-text"),
                    parent.attribute("data-rui-suffix"),
                ) {
                    Some(format!("{prefix}{{{field}}}{suffix}"))
                } else {
                    text.text().map(str::to_owned)
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let binding = n
            .descendants()
            .find_map(|n| n.attribute("data-text"))
            .map(str::to_owned);
        Self { label, binding }
    }
}

/// Publish a host-readable control stream with names kept in the binary only when used.
pub(crate) fn emit<'a>(names: impl Iterator<Item = &'a Name>) -> String {
    let mut out=String::from("/// Visit this view's visible controls after layout, including their bounds, labels and input state.\npub fn visit_controls(state:&rustyui_canvas::Interaction,visit:impl FnMut(rustyui_canvas::AccessibleControl)) {\nstate.visit_controls(&PAGE,&[");
    for name in names {
        write!(out, "({:?},{:?}),", name.label, name.binding).unwrap();
    }
    out.push_str("],visit);\n}\n");
    out
}
