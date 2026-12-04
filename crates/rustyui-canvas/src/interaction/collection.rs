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
        if self
            .collection
            .as_ref()
            .is_some_and(|c| c.matches(template, rows))
        {
            return Ok(());
        }
        let size = self
            .viewport
            .ok_or("resize the collection page before drawing")?;
        let next = Collection::build(template, rows)?;
        let geometry = (template.reflow)(size, &next.nodes)?;
        let focused = self
            .focus
            .and_then(|i| self.collection.as_ref()?.buttons.get(i))
            .map(|(id, _)| *id);
        self.focus =
            focused.and_then(|id| next.buttons.iter().position(|(target, _)| *target == id));
        self.install_geometry(geometry);
        self.collection = Some(Box::new(next));
        self.pressed = None;
        self.space = None;
        self.activated = None;
        self.outside_down = false;
        self.reveal_focus(page);
        self.hovered = self.pointer.and_then(|p| self.hit(page, p));
        Ok(())
    }
    /// Return the document-order occurrences of the last successful collection layout.
    pub fn instances(&self) -> &[InstanceNode] {
        self.collection.as_ref().map_or(&[], |c| c.nodes.as_slice())
    }
    /// Look up the authored button and optional model key for a live collection control.
    pub fn row_target(&self, button: usize) -> Option<Activation> {
        self.collection
            .as_ref()?
            .buttons
            .get(button)
            .map(|(id, _)| *id)
    }
    /// Consume a native activation including the stable row key for a repeated control.
    pub fn take_action(&mut self) -> Option<Activation> {
        let index = self.activated.take()?;
        match &self.collection {
            Some(c) => c.buttons.get(index).map(|(target, _)| *target),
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
