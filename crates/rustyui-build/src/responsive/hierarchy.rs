//! Generate borrowed projections and parent ranges for nested collection instances.
use super::rows::Group;
use crate::{binding, each::Each};
use std::fmt::Write;

/// Resolve a repeated collection relative to its immediately enclosing row.
pub(super) fn name(decl: &Each, parent: Option<&Group>) -> Result<(String, String), String> {
    match (parent, decl.list.split_once('.')) {
        (None, None) => Ok((decl.list.clone(), decl.list.clone())),
        (Some(p), Some((owner, field))) if owner == p.decl.alias => {
            Ok((format!("{}_{}", p.name, field), field.into()))
        }
        _ => Err(
            "nested each requires a collection on the enclosing row, such as shelf.cards as card"
                .into(),
        ),
    }
}
/// Generate the expression that borrows a collection at this traversal level.
pub(super) fn source(group: &Group, i: usize) -> String {
    if group.parent.is_some() {
        format!("group_{i}")
    } else {
        format!("props.{}", binding::rust_name(&group.name))
    }
}
/// Index nested row references without cloning model values or text.
pub(super) fn index_rows(groups: &[Group]) -> String {
    let mut code = String::new();
    for (i, g) in groups.iter().enumerate() {
        if let Some(p) = g.parent {
            let parent = source(&groups[p], p);
            let member = binding::rust_name(&g.member);
            writeln!(code,"let group_{i}:Vec<_>={parent}.iter().flat_map(|parent|parent.{member}()).collect();").unwrap();
        }
    }
    code
}
/// Generate the exclusive child sequence boundaries for every parent occurrence.
pub(super) fn prepare(groups: &[Group]) -> (String, String) {
    let mut code = index_rows(groups);
    let mut segments = Vec::new();
    if code.is_empty() {
        return (code, String::new());
    }
    for (i, g) in groups.iter().enumerate() {
        if let Some(p) = g.parent {
            let parent = source(&groups[p], p);
            let member = binding::rust_name(&g.member);
            writeln!(code,"let ends_{i}:Vec<usize>={parent}.iter().scan(0usize,|sum,p|{{*sum+=p.{member}().len();Some(*sum)}}).collect();").unwrap();
            segments.push(format!("Some(({p},ends_{i}.as_slice()))"));
        } else {
            segments.push("None".into());
        }
    }
    (code, format!(",&[{}]", segments.join(",")))
}
