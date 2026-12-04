//! Prove a repeated row has a fixed vertical stride before enabling a bounded native layout window.
use super::style::Css;
use roxmltree::Node;

/// Require a single repeated row under a vertically scrolling, undecorated column.
pub(super) fn validate(
    node: Node<'_, '_>,
    root: Node<'_, '_>,
    parent: &Css,
    row: &Css,
) -> Result<u16, &'static str> {
    if node.attribute("virtual") != Some("true")
        || !node.has_attribute("each")
        || node.parent_element() != Some(root)
        || node.next_siblings().skip(1).any(|n| n.is_element())
    {
        return Err("virtual=true requires the last direct each child of the scroll root");
    }
    if ![
        ("display", "flex"),
        ("flex-direction", "column"),
        ("overflow-y", "auto"),
    ]
    .iter()
    .all(|(k, v)| parent.get(*k).is_some_and(|s| s == v))
        || ["gap", "padding", "justify-content", "flex-wrap"]
            .iter()
            .any(|k| parent.contains_key(*k))
    {
        return Err("virtual rows need a scrolling flex column without padding, gap, wrapping or justification");
    }
    stride(node, row)
}

/// Check a header or row whose height contributes to virtual document coordinates.
pub(super) fn stride(node: Node<'_, '_>, row: &Css) -> Result<u16, &'static str> {
    if row.get("flex-shrink").map(String::as_str) != Some("0")
        || [
            "min-height",
            "max-height",
            "flex",
            "flex-basis",
            "flex-grow",
            "margin",
        ]
        .iter()
        .any(|k| row.contains_key(*k))
        || row.get("display").is_some_and(|s| s == "none")
        || node.has_attribute("data-rui-if")
    {
        return Err("a virtual row needs flex-shrink:0 and a fixed height; put conditional content inside it");
    }
    row.get("height")
        .and_then(|s| s.strip_suffix("px"))
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|h| *h > 0)
        .ok_or("virtual rows require a positive whole-pixel CSS height (1–65535px)")
}
