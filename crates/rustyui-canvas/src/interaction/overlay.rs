//! Reconcile controlled panels with Rust props and report user-originated visibility edits.
use super::Interaction;
use crate::{Edit, Page};

impl Interaction {
    /// Reconcile the page's controlled overlays before paint. None leaves that panel under local control.
    pub fn sync_open(
        &mut self,
        page: &Page<'_>,
        bindings: &[(&'static str, Option<bool>)],
    ) -> Result<(), String> {
        let mut requested = None;
        for &(id, value) in bindings {
            if !page.controls.popovers.iter().any(|panel| panel.id == id) {
                return Err(format!("unknown controlled overlay '{id}'"));
            }
            if value == Some(true) && requested.replace(id).is_some() {
                return Err("only one bound overlay can be open on a page at a time".into());
            }
        }
        if let Some(id) = requested {
            if !self.is_open(id) {
                self.dismiss();
                self.show(page, id, self.focus);
                self.refresh_overlay_pointer(page);
            }
        } else if bindings
            .iter()
            .any(|&(id, value)| self.is_open(id) && value == Some(false))
        {
            self.dismiss();
            self.refresh_overlay_pointer(page);
        }
        Ok(())
    }

    /// Invalidate an old press and recompute hover when the application changes the active overlay.
    fn refresh_overlay_pointer(&mut self, page: &Page<'_>) {
        self.pressed = None;
        self.space = None;
        self.outside_down = false;
        self.hovered = self.pointer.and_then(|at| self.hit(page, at));
    }

    /// Drain visibility edits from the last input in close-then-open order. Model reconciliation emits none.
    pub fn take_open_edits(&mut self) -> impl Iterator<Item = Edit<'static>> {
        let (closed, opened) = std::mem::take(&mut self.open_edits);
        closed
            .map(|panel| Edit::Open { panel, open: false })
            .into_iter()
            .chain(opened.map(|panel| Edit::Open { panel, open: true }))
    }
}
