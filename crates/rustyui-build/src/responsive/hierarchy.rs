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
/// Emit borrowed row references, optionally indexing parent boundaries for ancestor projections.
fn indexes(groups: &[Group], refs: &[bool], ends: &[bool]) -> String {
    let mut code = String::new();
    for (i, g) in groups.iter().enumerate() {
        if let Some(p) = g.parent {
            let parent = source(&groups[p], p);
            let member = binding::rust_name(&g.member);
            if refs[i] {
                writeln!(
                    code,
                    "let group_{i}:Vec<_>={parent}.iter().flat_map(|p|p.{member}()).collect();"
                )
                .unwrap();
            }
            if ends[i] {
                writeln!(code,"let ends_{i}:Vec<usize>={parent}.iter().scan(0usize,|sum,p|{{*sum+=p.{member}().len();Some(*sum)}}).collect();").unwrap();
            }
        }
    }
    code
}
/// Build only the row-reference and parent indexes needed by actual paint reads.
pub(super) fn paint_rows(nodes: &[super::BoxDef], groups: &[Group]) -> String {
    reads(
        groups,
        nodes.iter().flat_map(|n| {
            [n.field.as_deref(), n.model.fill.as_deref()]
                .into_iter()
                .flatten()
                .map(move |f| (n, f))
        }),
    )
}

/// Generate only the group indexes needed by labels participating in content measurement.
pub(super) fn measure_rows(nodes: &[super::BoxDef], groups: &[Group]) -> String {
    reads(
        groups,
        nodes
            .iter()
            .filter(|n| n.measures_text)
            .filter_map(|n| Some((n, n.field.as_deref()?))),
    )
}

/// Collect the nested owners and parent endpoints needed to access the supplied fields.
fn reads<'a>(
    groups: &[Group],
    fields: impl Iterator<Item = (&'a super::BoxDef, &'a str)>,
) -> String {
    let mut refs = vec![false; groups.len()];
    let mut ends = refs.clone();
    for (n, f) in fields {
        if let Some(owner) = owner(n.group, groups, f) {
            let mut g = n.group.unwrap();
            while g != owner {
                ends[g] = true;
                g = groups[g].parent.unwrap();
            }
            refs[owner] = true;
        }
    }
    for i in (0..groups.len()).rev() {
        if let Some(p) = groups[i].parent {
            if refs[i] || ends[i] {
                refs[p] = true;
            }
        }
    }
    indexes(groups, &refs, &ends)
}
/// Generate the exclusive child sequence boundaries for every parent occurrence.
pub(super) fn prepare(groups: &[Group]) -> (String, String) {
    if !groups.iter().any(|g| g.parent.is_some()) {
        return (String::new(), String::new());
    }
    let all = vec![true; groups.len()];
    let code = indexes(groups, &all, &all);
    let segments = groups
        .iter()
        .enumerate()
        .map(|(i, g)| {
            g.parent.map_or_else(
                || "None".into(),
                |p| format!("Some(({p},ends_{i}.as_slice()))"),
            )
        })
        .collect::<Vec<_>>();
    (code, format!(",&[{}]", segments.join(",")))
}

/// Locate a field's lexical row owner across enclosing collection templates.
pub(super) fn owner(mut group: Option<usize>, groups: &[Group], field: &str) -> Option<usize> {
    let (alias, _) = field.split_once('.')?;
    while let Some(g) = group {
        if groups[g].decl.alias == alias {
            return Some(g);
        }
        group = groups[g].parent;
    }
    None
}
/// Validate a scalar projection against the owning collection in its lexical scope.
pub(super) fn field(group: Option<usize>, groups: &[Group], raw: &str) -> Result<String, String> {
    crate::each::text_field(raw, owner(group, groups, raw).map(|g| &groups[g].decl))
}
