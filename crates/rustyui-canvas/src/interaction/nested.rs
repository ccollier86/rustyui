//! Scope repeated child identities to their full model path and expose those keys for app actions.
use super::Interaction;
use crate::{ChildRange, CollectionTemplate, ModelConditions, Page, RowKeys, RowRules};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Index {
    raw: Vec<Vec<u64>>,
    ends: Vec<Option<(usize, Vec<usize>)>>,
    ids: HashMap<(usize, Vec<u64>), u64>,
    paths: HashMap<(usize, u64), Vec<u64>>,
    next: u64,
    template: Option<&'static CollectionTemplate>,
}
impl Index {
    /// Compare the current parent boundaries and ordered keys before allocating a replacement index.
    fn matches(&self, rows: &[RowKeys<'_>], segments: &[ChildRange<'_>]) -> bool {
        self.raw.len() == rows.len()
            && self.ends.len() == segments.len()
            && self
                .ends
                .iter()
                .zip(segments)
                .all(|(saved, live)| saved.as_ref().map(|(p, e)| (*p, e.as_slice())) == *live)
            && self.raw.iter().zip(rows).all(|(keys, source)| {
                keys.len() == source.len
                    && keys.iter().enumerate().all(|(i, k)| *k == (source.get)(i))
            })
    }
    /// Allocate private identities only for child paths and validate sibling uniqueness before publication.
    fn project(
        &mut self,
        old: Option<&Index>,
        rows: &[RowKeys<'_>],
        segments: &[ChildRange<'_>],
    ) -> Result<Vec<Vec<u64>>, String> {
        let mut groups: Vec<Vec<u64>> = Vec::with_capacity(rows.len());
        if rows.len() != segments.len() {
            return Err("missing child collection ranges".into());
        }
        for (g, (source, segment)) in rows.iter().zip(segments).enumerate() {
            let mut keys = Vec::with_capacity(source.len);
            if let Some((parent, ends)) = segment {
                let owners = groups.get(*parent).ok_or("missing parent collection")?;
                if ends.len() != owners.len() || ends.last().copied().unwrap_or(0) != source.len {
                    return Err("child ranges disagree with model rows".into());
                }
                let mut start = 0;
                for (&owner, &end) in owners.iter().zip(*ends) {
                    if end < start || end > source.len {
                        return Err("invalid child range".into());
                    }
                    for i in start..end {
                        let mut path = self
                            .paths
                            .get(&(*parent, owner))
                            .cloned()
                            .unwrap_or_else(|| vec![owner]);
                        let raw = (source.get)(i);
                        path.push(raw);
                        let identity = (g, path);
                        let id = match old.and_then(|o| o.ids.get(&identity)) {
                            Some(&id) => id,
                            None => {
                                self.next = self
                                    .next
                                    .checked_add(1)
                                    .ok_or("exhausted nested row identities")?;
                                self.next
                            }
                        };
                        self.paths.insert((g, id), identity.1.clone());
                        if self.ids.insert(identity, id).is_some() {
                            return Err(format!(
                                "duplicate row key {raw} in '{}' for the same parent",
                                source.name
                            ));
                        }
                        keys.push(id);
                    }
                    start = end;
                }
            } else {
                keys.extend((0..source.len).map(source.get));
            }
            groups.push(keys);
        }
        Ok(groups)
    }
}
impl Interaction {
    /// Synchronize a hierarchy of borrowed keyed collections with the active native page.
    pub fn set_nested_rows(
        &mut self,
        page: &Page<'_>,
        template: &'static CollectionTemplate,
        rows: &[RowKeys<'_>],
        rules: &RowRules,
        model: Option<&ModelConditions<'_>>,
        segments: &[ChildRange<'_>],
    ) -> Result<(), String> {
        self.nested_regions(page, template, rows, rules, model, segments, None)
    }
    /// Reconcile the hierarchy and any compiler-provided surface geometry in the same transaction.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn nested_regions(
        &mut self,
        page: &Page<'_>,
        template: &'static CollectionTemplate,
        rows: &[RowKeys<'_>],
        rules: &RowRules,
        model: Option<&ModelConditions<'_>>,
        segments: &[ChildRange<'_>],
        regions: Option<&crate::RegionReader<'_>>,
    ) -> Result<(), String> {
        let old = self
            .nested
            .as_deref()
            .filter(|i| i.template.is_some_and(|t| std::ptr::eq(t, template)));
        if old.is_some_and(|index| index.matches(rows, segments)) {
            if let Some(c) = self
                .collection
                .as_ref()
                .filter(|c| std::ptr::eq(c.template, template))
            {
                if !self.row_state.dirty
                    && model.is_none_or(|read| c.nodes.iter().all(|n| read(n) == n.model))
                {
                    if let Some(read) = regions {
                        self.update_regions(page, read);
                    }
                    return Ok(());
                }
                let keys = c.keys.clone();
                let readers: Vec<_> = keys.iter().map(|k| move |i: usize| k[i]).collect();
                let projected: Vec<_> = rows
                    .iter()
                    .zip(&readers)
                    .map(|(r, get)| RowKeys {
                        name: r.name,
                        len: r.len,
                        get,
                    })
                    .collect();
                return self.reconcile_rows(
                    page, template, &projected, rules, None, model, segments, regions,
                );
            }
        }
        let mut next = Index {
            next: old.map_or(0, |i| i.next),
            template: Some(template),
            ..Default::default()
        };
        let groups = next.project(old, rows, segments)?;
        let readers: Vec<_> = groups.iter().map(|keys| move |i: usize| keys[i]).collect();
        let projected: Vec<_> = rows
            .iter()
            .zip(&readers)
            .map(|(source, get)| RowKeys {
                name: source.name,
                len: source.len,
                get,
            })
            .collect();
        self.reconcile_rows(
            page, template, &projected, rules, None, model, segments, regions,
        )?;
        next.raw = rows
            .iter()
            .map(|r| (0..r.len).map(r.get).collect())
            .collect();
        next.ends = segments
            .iter()
            .map(|s| s.map(|(p, e)| (p, e.to_vec())))
            .collect();
        self.nested = Some(Box::new(next));
        Ok(())
    }
    /// Read the model keys from the outermost collection down to a mounted child control.
    pub fn row_path(&self, button: usize) -> Option<&[u64]> {
        let c = self.collection.as_ref()?;
        let (action, index) = c.buttons.get(button)?;
        let tree = self.nested.as_deref()?;
        if !std::ptr::eq(tree.template?, c.template) {
            return None;
        }
        let node = c.nodes.get(*index)?;
        let group = c
            .template
            .repeats
            .iter()
            .rposition(|&(a, b)| (a..b).contains(&node.template))?;
        tree.paths.get(&(group, action.key?)).map(Vec::as_slice)
    }
    /// Read the full path of a pending nested action before consuming it.
    pub fn activated_row_path(&self) -> Option<&[u64]> {
        self.row_path(self.activated?)
    }
    /// Read the complete path of a focused nested control.
    pub fn focused_row_path(&self) -> Option<&[u64]> {
        self.row_path(self.focus?)
    }
}
