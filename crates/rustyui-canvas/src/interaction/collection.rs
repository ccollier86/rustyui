//! Reconcile live row identities with focus, pointer state and native geometry for one mounted page.
use super::Interaction;
use crate::{collection::Collection, Activation, CollectionTemplate, InstanceNode, Page, RowKeys};

impl Interaction {
    /// Prepare rows for painting. On invalid keys or layout errors the last successful state is retained.
    pub fn set_rows(
        &mut self,
        page: &Page<'_>,
        template: &'static CollectionTemplate,
        rows: &[RowKeys<'_>],
    ) -> Result<(), String> {
        self.set_rows_with(page, template, rows, &crate::RowRules::default())
    }
    /// Synchronize checked keys, compiled flag dependencies and the visible layout window.
    pub fn set_rows_with(
        &mut self,
        page: &Page<'_>,
        template: &'static CollectionTemplate,
        rows: &[RowKeys<'_>],
        rules: &crate::RowRules,
    ) -> Result<(), String> {
        self.set_rows_versioned(page, template, rows, rules, None)
    }
    /// Reuse verified keys when the caller supplies the same revision, even during a virtual window change.
    pub fn set_rows_versioned(
        &mut self,
        page: &Page<'_>,
        template: &'static CollectionTemplate,
        rows: &[RowKeys<'_>],
        rules: &crate::RowRules,
        version: Option<crate::RowVersion<'_>>,
    ) -> Result<(), String> {
        self.set_rows_with_model(page, template, rows, rules, version, None)
    }
    /// Reconcile model-owned visibility and availability even when row keys are unchanged.
    pub fn set_rows_with_model(
        &mut self,
        page: &Page<'_>,
        template: &'static CollectionTemplate,
        rows: &[RowKeys<'_>],
        rules: &crate::RowRules,
        version: Option<crate::RowVersion<'_>>,
        model: Option<&crate::ModelConditions<'_>>,
    ) -> Result<(), String> {
        self.reconcile_rows(page, template, rows, rules, version, model, &[], None)
    }
    /// Atomically publish row geometry with the supplied parent-specific child ranges.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn reconcile_rows(
        &mut self,
        page: &Page<'_>,
        template: &'static CollectionTemplate,
        rows: &[RowKeys<'_>],
        rules: &crate::RowRules,
        version: Option<crate::RowVersion<'_>>,
        model: Option<&crate::ModelConditions<'_>>,
        segments: &[crate::ChildRange<'_>],
        regions: Option<&crate::RegionReader<'_>>,
    ) -> Result<(), String> {
        if template.repeats.len() != rows.len() {
            return Err("collection input count disagrees with its template".into());
        }
        let revision = version.map(|v| v.revision);
        let same = self.collection.as_ref().filter(|c| match revision {
            Some(_) => {
                c.revision == revision
                    && std::ptr::eq(c.template, template)
                    && c.keys.iter().zip(rows).all(|(k, r)| k.len() == r.len)
            }
            None => c.revision.is_none() && c.matches(template, rows),
        });
        let size = self
            .viewport
            .ok_or("resize the collection page before drawing")?;
        let window = match rules.virtual_height {
            Some(h) if h > 0 && rows.len() == 1 => Some(crate::windowed::Window::new(
                rows[0].len,
                h,
                size.1,
                self.scroll_y(),
                rules.prefix_height,
            )?),
            Some(_) => {
                return Err("virtual lists require one collection and a positive row height".into())
            }
            None => None,
        };
        let same_keys = same.is_some();
        if same.is_some_and(|c| c.window == window) && !self.row_state.dirty {
            let Some(read) = model else {
                if let Some(read) = regions {
                    self.update_regions(page, read);
                }
                return Ok(());
            };
            let c = same.unwrap();
            if c.nodes.iter().all(|n| read(n).0 == n.model.0) {
                self.update_row_availability(page, read);
                if let Some(read) = regions {
                    self.update_regions(page, read);
                }
                return Ok(());
            }
        }
        let same = self.collection.as_ref().filter(|_| same_keys);
        let keys = match same {
            Some(c) => c.keys.clone(),
            None => Collection::checked_keys(rows)?,
        };
        let mut next = Collection::mount_ranges(template, keys.clone(), window, segments)?;
        next.revision = revision;
        for index in 0..next.nodes.len() {
            let template = next.nodes[index].template;
            let read = |flag: &crate::Flag| -> Result<bool, &'static str> {
                if let Some(group) = flag.group {
                    let key = next
                        .owning_key(index, group)
                        .ok_or("compiled flag has no owning row")?;
                    Ok(self.row_state.read(group, key, flag.slot, flag.initial))
                } else {
                    Ok(self.local_flag(flag.slot, flag.initial))
                }
            };
            let active = |rules: &[(usize, crate::Flag)]| -> Result<Option<bool>, &str> {
                rules
                    .binary_search_by_key(&template, |(id, _)| *id)
                    .ok()
                    .map(|i| read(&rules[i].1))
                    .transpose()
            };
            let hidden = active(rules.visibility)? == Some(false);
            let disabled = active(rules.disabled)? == Some(true);
            let node = &mut next.nodes[index];
            node.hidden = hidden;
            node.local_disabled = disabled;
            node.disabled = disabled;
            if let Some(read) = model {
                node.model = read(node);
                node.hidden |= node.model.0;
                node.disabled |= node.model.1;
            }
        }
        if let Some(read) = regions {
            next.bind_regions(read);
        }
        let geometry = next.geometry(size)?;
        if !same_keys {
            self.row_state.retain(|g, key| {
                rows.get(g).is_some_and(|r| {
                    version
                        .and_then(|v| v.contains)
                        .map_or_else(|| keys[g].contains(&key), |has| has(r.name, key))
                })
            });
        }
        self.row_state.dirty = false;
        let focused = self
            .focus
            .and_then(|i| self.collection.as_ref()?.buttons.get(i))
            .map(|(id, _)| *id);
        self.focus =
            focused.and_then(|id| next.buttons.iter().position(|(target, _)| *target == id));
        let grab = self.thumb_grab;
        self.install_geometry(geometry);
        if same_keys {
            self.thumb_grab = grab;
        }
        self.collection = Some(Box::new(next));
        self.pressed = None;
        self.space = None;
        self.activated = None;
        self.outside_down = false;
        if self.focus.is_some_and(|i| !self.eligible(page, i)) {
            self.focus = None;
        }
        if let Some(back) = self.focus_edge.take() {
            self.focus =
                super::cycle(self.button_count(page), None, back).find(|i| self.tabbable(page, *i));
            self.reveal_focus(page);
        } else if !same_keys {
            self.reveal_focus(page);
        }
        self.hovered = self.pointer.and_then(|p| self.hit(page, p));
        Ok(())
    }
    /// Detect document-wide tab wrap when the opposite end has no mounted controls yet.
    pub(super) fn virtual_wrap(&self, back: bool, next: Option<usize>) -> bool {
        let Some(c) = self.collection.as_ref() else {
            return false;
        };
        let Some(window) = &c.window else {
            return false;
        };
        let wraps = match (self.focus, next) {
            (Some(old), Some(new)) => {
                if back {
                    new >= old
                } else {
                    new <= old
                }
            }
            (None, Some(_)) => back,
            _ => false,
        };
        wraps
            && if back {
                window.rows.end < c.keys[0].len()
            } else {
                window.rows.start > 0
            }
    }
    /// Synchronize semantic selection for hosts and native styling without a layout pass.
    pub fn set_row_selection(&mut self, read: impl Fn(&InstanceNode) -> Option<bool>) {
        if let Some(c) = self.collection.as_mut() {
            for node in &mut c.nodes {
                node.selected = read(node);
            }
        }
    }
    /// Return the document-order occurrences of the last successful collection layout.
    pub fn instances(&self) -> &[InstanceNode] {
        self.collection.as_ref().map_or(&[], |c| c.nodes.as_slice())
    }
    /// Look up the authored button and optional model key for a live collection control.
    pub fn row_target(&self, button: usize) -> Option<Activation> {
        let mut target = self.internal_target(button)?;
        if let Some(path) = self.row_path(button) {
            target.key = path.last().copied();
        }
        Some(target)
    }
    /// Return the private reconciliation identity, distinct for identical keys in separate shelves.
    pub(super) fn internal_target(&self, button: usize) -> Option<Activation> {
        self.collection
            .as_ref()?
            .buttons
            .get(button)
            .map(|(a, _)| *a)
    }
    /// Consume a native activation including the stable row key for a repeated control.
    pub fn take_action(&mut self) -> Option<Activation> {
        let index = self.activated.take()?;
        match &self.collection {
            Some(_) => self.row_target(index),
            None => Some(Activation {
                control: index,
                key: None,
            }),
        }
    }
    /// Resolve compiled input metadata for a live control.
    pub(super) fn source_button(&self, i: usize) -> usize {
        self.collection
            .as_ref()
            .and_then(|c| c.buttons.get(i))
            .map_or(i, |(target, _)| target.control)
    }
    /// Return the responsive box carrying a live control, or the static page's box index.
    pub(super) fn button_node(&self, page: &Page<'_>, i: usize) -> Option<usize> {
        match &self.collection {
            Some(c) => c.buttons.get(i).map(|(_, node)| *node),
            None => page.button_nodes.get(i).copied(),
        }
    }
    /// Count controls in current keyboard navigation order.
    pub(super) fn button_count(&self, page: &Page<'_>) -> usize {
        self.collection
            .as_ref()
            .map_or_else(|| page.controls.buttons.len(), |c| c.buttons.len())
    }
}
