//! Generate the typed action dispatch table for a responsive page with repeated controls.
use super::BoxDef;
use std::{collections::BTreeMap, fmt::Write};

/// Emit one typed action map, preserving row keys and rejecting incompatible payloads on identically named actions.
pub(super) fn actions(out: &mut String, nodes: &[BoxDef]) -> Result<(), (usize, String)> {
    let mut names = BTreeMap::new();
    let mut arms = String::new();
    for (i, (source, n)) in nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.control.is_some())
        .enumerate()
    {
        let name = &n.control.as_ref().unwrap().action;
        if name.is_empty() {
            continue;
        }
        let keyed = n.group.is_some();
        if names.insert(name, keyed).is_some_and(|old| old != keyed) {
            return Err((source, format!("action '{name}' is used both inside and outside a collection; give these payloads distinct names")));
        }
        let (pattern, payload) = if keyed {
            ("Some(key)", " { key }")
        } else {
            ("None", "")
        };
        writeln!(
            arms,
            "        ({i}, {pattern}) => Some(Action::{name}{payload}),"
        )
        .unwrap();
    }
    if names.is_empty() {
        return Ok(());
    }
    out.push_str("/// Actions emitted by this page.\n#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub enum Action {\n");
    for (name, keyed) in names {
        writeln!(
            out,
            "    /// Activate {name}.\n    {name}{},",
            if keyed {
                " {\n        /// Stable application row key.\n        key:u64 }"
            } else {
                ""
            }
        )
        .unwrap();
    }
    writeln!(out,"}}\n/// Dispatch the authored control and its stable row identity.\npub fn action(target:rustyui_canvas::Activation)->Option<Action> {{\n    match (target.control,target.key) {{\n{arms}        _=>None,\n    }}\n}}").unwrap();
    Ok(())
}
