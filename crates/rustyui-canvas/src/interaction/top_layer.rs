//! Composite one responsive modal over a retained page and restore its keyed focus owner on dismissal.
use super::Interaction;
use crate::{Activation, Input, LayerView, Page, Painter};

pub(super) struct Modal {
    page: &'static Page<'static>,
    state: Interaction,
    opener: Option<(Activation, Vec<u64>)>,
}

impl Modal {
    /// Cancel capture and IME composition when the containing window loses focus or changes routes.
    pub(super) fn blur(&mut self) -> bool {
        self.state.handle_page(self.page, Input::Blur)
    }
}

impl Interaction {
    /// Paint the base and then the optional full-viewport dialog or drawer. Resize the base first.
    /// Passing None restores focus. A change of modal page preserves the original base opener.
    pub fn paint_layers(
        &mut self,
        painter: &mut impl Painter,
        base: &impl LayerView,
        modal: Option<&impl LayerView>,
    ) -> Result<(), String> {
        let viewport = self
            .viewport
            .ok_or("resize the responsive base before painting layers")?;
        let page = base.page();
        if let Some(view) = modal {
            let entering = self
                .top
                .as_ref()
                .is_none_or(|old| !std::ptr::eq(old.page, view.page()));
            if entering {
                let mut state = Interaction {
                    directional: true,
                    trapped: true,
                    ..Default::default()
                };
                state.resize(view.page(), viewport)?;
                view.prepare_with_painter(&mut state, painter)?;
                let opener = match self.top.take() {
                    Some(previous) => previous.opener,
                    None => self.focus.map(|i| {
                        (
                            self.target_at(i),
                            self.row_path(i).unwrap_or_default().to_vec(),
                        )
                    }),
                };
                self.handle_page(page, Input::Blur);
                self.focus = None;
                self.activated = None;
                self.top = Some(Box::new(Modal {
                    page: view.page(),
                    state,
                    opener,
                }));
            }
            base.prepare_with_painter(self, painter)?;
            base.draw(self, painter)?;
            let top = self.top.as_mut().expect("mounted modal");
            if !entering {
                top.state.resize(top.page, viewport)?;
                view.prepare_with_painter(&mut top.state, painter)?;
            }
            if top.state.focus.is_none() {
                top.state.choose_layer_focus(top.page, None, None);
                top.state.reveal_focus(top.page);
            }
            view.draw(&mut top.state, painter)
        } else {
            base.prepare_with_painter(self, painter)?;
            if let Some(top) = self.top.take() {
                self.choose_layer_focus(page, top.opener, base.fallback_control());
            }
            base.draw(self, painter)
        }
    }

    /// Prefer the exact opener, a selected control, an authored fallback, then the first enabled control.
    /// Keep the existing page scroll position when restoring focus after dismissal.
    fn choose_layer_focus(
        &mut self,
        page: &Page<'_>,
        opener: Option<(Activation, Vec<u64>)>,
        fallback: Option<usize>,
    ) {
        let candidates = || (0..self.button_count(page)).filter(|&i| self.tabbable(page, i));
        let exact = opener.and_then(|(target, path)| {
            candidates().find(|&i| {
                self.target_at(i) == target && self.row_path(i).unwrap_or_default() == path
            })
        });
        self.focus = exact
            .or_else(|| {
                candidates().find(|&i| {
                    self.collection
                        .as_ref()
                        .is_some_and(|c| c.nodes[c.buttons[i].1].selected == Some(true))
                })
            })
            .or_else(|| {
                fallback.and_then(|source| candidates().find(|&i| self.source_button(i) == source))
            })
            .or_else(|| candidates().next());
        self.keyboard = true;
        self.focus_anchor = None;
    }

    /// Return the sole input owner for pointer, remote, text, accessibility and typed action dispatch.
    /// Coordinates stay in the same logical viewport on both pages, including the modal backdrop.
    pub fn input_layer<'a, 'p>(
        &'a mut self,
        base: &'p Page<'p>,
    ) -> (&'p Page<'p>, &'a mut Interaction) {
        match self.top {
            Some(ref mut top) => (top.page, &mut top.state),
            None => (base, self),
        }
    }

    /// Report whether a responsive layer currently owns input for this page.
    pub fn has_top_layer(&self) -> bool {
        self.top.is_some()
    }
}
