//! Validate overlay and tab relationships and lower them to static native navigation metadata.
use crate::Diagnostic;
use roxmltree::Node;
use std::{collections::BTreeMap, path::Path};

/// True for an element painted and hit-tested in the page's top layer.
pub(crate) fn overlay(n: Node<'_, '_>) -> bool {
    n.has_attribute("popover") || n.has_tag_name("dialog")
}

/// Resolve a top-layer box's declarative placement against the logical viewport.
pub(crate) fn placed_origin(
    n: Node<'_, '_>,
    viewport: (i32, i32),
    size: (Option<i32>, Option<i32>),
    explicit: bool,
) -> Result<Option<(i32, i32)>, &'static str> {
    let Some(place) = n.attribute("data-place") else {
        return Ok(None);
    };
    if !overlay(n) || explicit {
        return Err("placement requires a top-layer panel without explicit left or top");
    }
    let (w, h) = size
        .0
        .zip(size.1)
        .ok_or("a placed panel needs both width and height")?;
    match place {
        "center" => Ok(Some(((viewport.0 - w) / 2, (viewport.1 - h) / 2))),
        "right" => Ok(Some((viewport.0 - w, 0))),
        _ => Err("panel placement must be center or right"),
    }
}

/// Find the enclosing overlay ID used for a control's interaction scope.
fn owner<'a>(n: Node<'a, '_>) -> Option<&'a str> {
    n.ancestors()
        .skip(1)
        .find(|p| overlay(*p))
        .and_then(|p| p.attribute("id"))
}

/// Validate a single tablist's ownership and emit descriptors shared by its tabs and panels.
fn read_tablist<'a, 'i>(
    list: Node<'a, 'i>,
    ids: &BTreeMap<&str, Node<'a, 'i>>,
    tabs: &mut BTreeMap<String, String>,
    path: &Path,
    source: &str,
) -> Result<(), Diagnostic> {
    let err =
        |n: Node<'_, '_>, message: &str| Diagnostic::at(path, source, n.range().start, message);
    let group = list
        .attribute("id")
        .filter(|s| !s.is_empty())
        .ok_or_else(|| err(list, "tablist requires an id"))?;
    let mut selected = 0;
    for tab in list.children().filter(|t| t.is_element()) {
        if tab.attribute("role") != Some("tab") {
            return Err(err(tab, "tablist children must be tab buttons"));
        }
        let id = tab
            .attribute("aria-controls")
            .ok_or_else(|| err(tab, "tab requires aria-controls naming a tabpanel"))?;
        let panel = ids
            .get(id)
            .filter(|p| p.attribute("role") == Some("tabpanel") && owner(**p) == owner(tab))
            .ok_or_else(|| err(tab, "tab must name a tabpanel in the same overlay or page"))?;
        let in_panel = |n: Node<'_, '_>| {
            n.ancestors()
                .skip(1)
                .any(|p| p.attribute("role") == Some("tabpanel"))
        };
        if in_panel(*panel) || in_panel(tab) {
            return Err(err(tab, "nested tab groups are unsupported"));
        }
        let initial = match tab.attribute("aria-selected") {
            Some("true") => true,
            None | Some("false") => false,
            _ => return Err(err(tab, "aria-selected is true or false")),
        };
        selected += usize::from(initial);
        let descriptor = format!(
            "rustyui_canvas::Tab {{ group: {group:?}, panel: {id:?}, initial: {initial} }}"
        );
        if tabs.insert(id.into(), descriptor).is_some() {
            return Err(err(tab, "a tabpanel must belong to exactly one tab"));
        }
    }
    if selected != 1 {
        return Err(err(
            list,
            "a tablist requires exactly one initially selected tab",
        ));
    }
    Ok(())
}

pub(crate) struct Widgets {
    tabs: BTreeMap<String, String>,
}
impl Widgets {
    /// Check each tablist, its panels and the declared dialog commands in the authored document.
    pub fn read(root: Node<'_, '_>, path: &Path, source: &str) -> Result<Self, Diagnostic> {
        let mut tabs = BTreeMap::new();
        let err = |n: Node<'_, '_>, s: &str| Diagnostic::at(path, source, n.range().start, s);
        let by_id: BTreeMap<_, _> = root
            .descendants()
            .filter_map(|n| Some((n.attribute("id")?, n)))
            .collect();
        for n in root.descendants().filter(|n| n.is_element()) {
            let role = n.attribute("role");
            if n.has_tag_name("dialog")
                && (n.parent_element() != Some(root) || n.attribute("id").unwrap_or("").is_empty())
            {
                return Err(err(
                    n,
                    "a dialog requires an ID and must be a direct child of main",
                ));
            }
            if (n.has_attribute("aria-controls") || n.has_attribute("aria-selected"))
                && role != Some("tab")
            {
                return Err(err(
                    n,
                    "aria-controls and aria-selected belong on a tab button",
                ));
            }
            match role {
                Some("tablist") if n.has_tag_name("div") => {
                    read_tablist(n, &by_id, &mut tabs, path, source)?;
                }
                Some("tab") if n.has_tag_name("button") && n.parent_element().and_then(|p| p.attribute("role")) == Some("tablist") => {}
                Some("tabpanel") if n.has_tag_name("section") && n.has_attribute("id") && !overlay(n) => {}
                None => {}
                _ => return Err(err(n, "use tablist on a div, tab on its button, or tabpanel on a section inside the page or overlay")),
            }
            if n.has_attribute("command") || n.has_attribute("commandfor") {
                let target = n
                    .attribute("commandfor")
                    .and_then(|id| by_id.get(id))
                    .filter(|p| p.has_tag_name("dialog"))
                    .ok_or_else(|| err(n, "commandfor must name a dialog on this page"))?;
                let valid = match n.attribute("command") {
                    Some("show-modal") => owner(n).is_none(),
                    Some("close") => owner(n) == target.attribute("id"),
                    _ => false,
                };
                if !valid {
                    return Err(err(n,"open a dialog from the page with show-modal, or close its own dialog with close"));
                }
            }
            if n.has_tag_name("button")
                && [
                    n.has_attribute("command"),
                    n.has_attribute("popovertarget"),
                    role == Some("tab"),
                ]
                .into_iter()
                .filter(|v| *v)
                .count()
                    > 1
            {
                return Err(err(n, "a button has only one tab or overlay command"));
            }
        }
        for n in root
            .descendants()
            .filter(|n| n.attribute("role") == Some("tabpanel"))
        {
            if !n.attribute("id").is_some_and(|id| tabs.contains_key(id)) {
                return Err(err(n, "tabpanel requires a corresponding tab button"));
            }
        }
        Ok(Self { tabs })
    }
    /// Return the native descriptor for this tabpanel or its controlling button.
    pub fn tab(&self, n: Node<'_, '_>) -> Option<&str> {
        let id = match n.attribute("role") {
            Some("tab") => n.attribute("aria-controls"),
            Some("tabpanel") => n.attribute("id"),
            _ => None,
        }?;
        self.tabs.get(id).map(String::as_str)
    }
    /// Emit interaction metadata for the button including its hidden or top-layer ancestors.
    pub fn behavior(&self, n: Node<'_, '_>, range: Option<&str>) -> Option<String> {
        let overlay = owner(n);
        let container = n
            .ancestors()
            .skip(1)
            .find(|p| p.attribute("role") == Some("tabpanel"))
            .and_then(|p| self.tab(p));
        let command = if let Some(spec) = range {
            format!("Range({spec})")
        } else if let Some((slot, _)) = n
            .attribute("data-rui-toggle")
            .and_then(crate::screen_conditions::local)
        {
            format!("Toggle({slot})")
        } else if let Some(t) = self.tab(n) {
            format!("Select({t})")
        } else if let Some(id) = n.attribute("commandfor") {
            let kind = if n.attribute("command") == Some("close") {
                "Close"
            } else {
                "Show"
            };
            format!("{kind}({id:?})")
        } else if overlay.is_some() || container.is_some() {
            "Button".into()
        } else {
            return None;
        };
        let within = container.map_or("None".into(), |t| format!("Some({t})"));
        Some(format!("rustyui_canvas::Behavior {{ overlay: {overlay:?}, within_tab: {within}, command: rustyui_canvas::Command::{command} }}"))
    }
}
