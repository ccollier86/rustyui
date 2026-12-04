//! Compile responsive state readers and button commands to native slot and row identities.
use super::BoxDef;
use roxmltree::Node;
use std::fmt::Write;

#[derive(Clone, Copy)]
pub(super) struct Flag {
    slot: usize,
    group: Option<usize>,
    initial: bool,
}

/// Decode a compiler-owned flag and distinguish row-private slots from forwarded page flags.
pub(super) fn read(
    node: Node<'_, '_>,
    attr: &str,
    group: Option<usize>,
    groups: &[super::rows::Group],
) -> Result<Option<Flag>, &'static str> {
    let Some(token) = node.attribute(attr) else {
        return Ok(None);
    };
    let (token, group) = if let Some(token) = token.strip_prefix('r') {
        let (depth, token) = match token.split_once('/') {
            None => (1, token),
            Some((depth, t)) => (depth.parse::<usize>().map_err(|_| "invalid row depth")?, t),
        };
        let mut owners = Vec::new();
        let mut owner = group;
        while let Some(g) = owner {
            owners.push(g);
            owner = groups[g].parent;
        }
        (
            token,
            Some(
                *owners
                    .len()
                    .checked_sub(depth)
                    .and_then(|i| owners.get(i))
                    .ok_or("missing row owner")?,
            ),
        )
    } else {
        (token, None)
    };
    let (slot, initial) =
        crate::screen_conditions::local(token).ok_or("invalid flag declaration")?;
    Ok(Some(Flag {
        slot,
        group,
        initial,
    }))
}

/// Emit only the dependencies and commands used by this page.
pub(super) fn tables(nodes: &[BoxDef], height: Option<u16>, prefix: i32) -> (String, String) {
    let mut visible = String::new();
    let mut disabled = String::new();
    let mut behaviors = String::new();
    for (i, node) in nodes.iter().enumerate() {
        for (flag, list) in [(node.visible, &mut visible), (node.disabled, &mut disabled)] {
            if let Some(Flag {
                slot,
                group,
                initial,
            }) = flag
            {
                write!(
                    list,
                    "({i},rustyui_canvas::Flag{{slot:{slot},group:{group:?},initial:{initial}}}),"
                )
                .unwrap();
            }
        }
        if let Some(c) = &node.control {
            let command = match c.toggle {
                Some(Flag {
                    slot,
                    group: Some(group),
                    ..
                }) => format!("ToggleRow{{group:{group},slot:{slot}}}"),
                Some(Flag { slot, .. }) => format!("Toggle({slot})"),
                None => node
                    .input
                    .as_ref()
                    .map_or_else(|| "Button".into(), |f| f.command()),
            };
            write!(behaviors,"rustyui_canvas::Behavior{{command:rustyui_canvas::Command::{command},..rustyui_canvas::Behavior::PLAIN}},").unwrap();
        }
    }
    if !nodes
        .iter()
        .any(|n| n.input.is_some() || n.control.as_ref().is_some_and(|c| c.toggle.is_some()))
    {
        behaviors.clear();
    }
    (format!("/// Compiled flag readers and virtual row policy.\nstatic RULES:rustyui_canvas::RowRules=rustyui_canvas::RowRules{{virtual_height:{height:?},prefix_height:{prefix},visibility:&[{visible}],disabled:&[{disabled}]}};\n"),behaviors)
}
