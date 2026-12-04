//! Check that a compiled section contains all required interaction and visibility scopes.
use crate::Diagnostic;
use roxmltree::Node;
use std::path::Path;

/// Validate a cropped root and its control links before emitting its standalone native module.
pub(crate) fn validate(path: &Path, source: &str, n: Node<'_, '_>) -> Result<(), Diagnostic> {
    if n.ancestors().skip(1).any(|a| {
        crate::screen_conditions::visible(a).is_some()
            || crate::screen_widgets::overlay(a)
            || a.has_attribute("role")
    }) || crate::screen_widgets::overlay(n)
    {
        return Err(Diagnostic::at(
            path,
            source,
            n.range().start,
            "select a section that includes its enclosing interaction and visibility scopes",
        ));
    }
    for child in n.descendants() {
        for id in ["commandfor", "aria-controls"]
            .into_iter()
            .filter_map(|a| child.attribute(a))
        {
            if !n.descendants().any(|c| c.attribute("id") == Some(id)) {
                return Err(Diagnostic::at(
                    path,
                    source,
                    child.range().start,
                    "selected section omits a control target",
                ));
            }
        }
        if child.attribute("role") == Some("tabpanel")
            && !n.descendants().any(|c| {
                c.attribute("aria-controls").is_some()
                    && c.attribute("aria-controls") == child.attribute("id")
            })
        {
            return Err(Diagnostic::at(
                path,
                source,
                child.range().start,
                "selected section omits a panel's tab button",
            ));
        }
    }
    Ok(())
}
