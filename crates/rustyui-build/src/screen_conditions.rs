//! Lower model-driven visibility and disabled state to shared paint and input predicates.
use crate::binding;
use roxmltree::Node;

/// Reject conditions on structures whose native lifetime is controlled by a different feature.
pub(crate) fn validate(n: Node<'_, '_>) -> Result<(), &'static str> {
    for (marker, ordinary) in [
        ("data-rui-if", "hidden"),
        ("data-rui-disabled", "disabled"),
        ("data-rui-toggle", ""),
    ] {
        if let Some(slot) = n.attribute(marker) {
            if local(slot).is_none() {
                return Err("invalid private boolean slot");
            }
            if n.has_attribute(ordinary) {
                return Err("a private flag already supplies the initial state");
            }
        }
    }
    if n.has_attribute("data-rui-toggle")
        && ["command", "popovertarget", "role"]
            .iter()
            .any(|a| n.has_attribute(*a))
    {
        return Err("a local toggle button cannot also control a tab or overlay");
    }
    if n.has_attribute("data-if") || n.has_attribute("data-rui-if") || n.has_attribute("hidden") {
        if n.has_tag_name("main")
            || n.descendants()
                .any(|c| c.attribute("role").is_some() || crate::screen_widgets::overlay(c))
        {
            return Err("place conditional content inside the page, tab panel or overlay");
        }
        if n.parent_element()
            .is_some_and(|p| p.has_attribute("data-samples"))
        {
            return Err("apply the visibility condition to the whole chart");
        }
        if n.attribute("hidden")
            .is_some_and(|v| !matches!(v, "" | "hidden"))
        {
            return Err("use the boolean hidden attribute for a conditional preview default");
        }
    }
    if n.attribute("role") == Some("tab")
        && (n.has_attribute("data-disabled")
            || n.has_attribute("data-rui-disabled")
            || n.has_attribute("disabled"))
    {
        return Err("disabled tabs are unsupported");
    }
    Ok(())
}

/// Decode a generated flag descriptor, validating both parts before emitting Rust.
pub(crate) fn local(token: &str) -> Option<(usize, bool)> {
    let (slot, default) = token.split_once(':')?;
    Some((slot.parse().ok()?, default.parse().ok()?))
}

/// Produce a typed boolean read with the authored HTML default for omitted Rust props.
fn predicate(n: Node<'_, '_>, attribute: &str, default: bool) -> Option<String> {
    let marker = if attribute == "data-if" {
        "data-rui-if"
    } else {
        "data-rui-disabled"
    };
    if let Some((slot, initial)) = n.attribute(marker).and_then(local) {
        return Some(format!("state.local_flag({slot}, {initial})"));
    }
    n.attribute(attribute).map(|name| {
        let field = binding::rust_name(name);
        format!("props.{field}.unwrap_or({default})")
    })
}

/// Return the predicate guarding this authored subtree, if it has any visibility condition.
pub(crate) fn visible(n: Node<'_, '_>) -> Option<String> {
    let default = !n.has_attribute("hidden");
    predicate(n, "data-if", default).or_else(|| (!default).then(|| "false".into()))
}

/// Compile the complete input predicate, including visibility inherited from enclosing boxes.
pub(crate) fn available(n: Node<'_, '_>) -> Option<String> {
    let mut tests = n.ancestors().filter_map(visible).collect::<Vec<_>>();
    if let Some(disabled) = predicate(n, "data-disabled", n.has_attribute("disabled")) {
        tests.push(format!("!{disabled}"));
    } else if n.has_attribute("disabled") {
        tests.push("false".into());
    }
    (!tests.is_empty()).then(|| tests.join(" && "))
}
