//! Lower model-driven visibility and disabled state to shared paint and input predicates.
use crate::binding;
use roxmltree::Node;

/// Reject conditions on structures whose native lifetime is controlled by a different feature.
pub(crate) fn validate(n: Node<'_, '_>) -> Result<(), &'static str> {
    if n.has_attribute("data-if") || n.has_attribute("hidden") {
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
        && (n.has_attribute("data-disabled") || n.has_attribute("disabled"))
    {
        return Err("disabled tabs are unsupported");
    }
    Ok(())
}

/// Produce a typed boolean read with the authored HTML default for omitted Rust props.
fn predicate(n: Node<'_, '_>, attribute: &str, default: bool) -> Option<String> {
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
