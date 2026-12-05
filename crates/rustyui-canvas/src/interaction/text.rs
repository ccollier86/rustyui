//! Synchronize focused text editors with Rust props, typed edits, and clipped native painting.
use super::Interaction;
use crate::{text_entry::Session, Command, Face, Page, Painter, TextCommand};

impl Interaction {
    /// Locate a non-repeated source control after surrounding keyed lists expand or move.
    pub fn page_control(&self, source: usize) -> Option<usize> {
        match &self.collection {
            Some(c) => c
                .buttons
                .iter()
                .position(|(a, _)| a.control == source && a.key.is_none()),
            None => Some(source),
        }
    }
    /// Indicate whether keyboard text events belong to the currently focused native field.
    pub fn editing_text(&self, page: &Page<'_>) -> bool {
        self.focus.is_some_and(|i| {
            matches!(
                page.behavior(self.source_button(i)).command,
                Command::TextInput
            )
        })
    }
    /// Retain selection across redraws and accept external changes to the controlled field.
    pub fn sync_text_input(&mut self, live: usize, source: usize, value: &str) {
        if self.focus != Some(live) {
            if self.editor.as_ref().is_some_and(|e| e.control == source) {
                self.editor = None;
            }
            return;
        }
        if self
            .editor
            .as_ref()
            .is_none_or(|e| e.control != source || e.value != value)
        {
            self.editor = Some(Box::new(Session::new(source, value)));
        }
    }
    /// Apply a keyboard edit and return a proposed model value only when the text changes.
    pub fn edit_text(&mut self, command: TextCommand) -> Option<(usize, &str)> {
        let e = self.editor.as_mut()?;
        e.command(command).then_some((e.control, e.value.as_str()))
    }
    /// Replace the selection with committed text and return its authored control index and proposed value.
    pub fn insert_text(&mut self, text: &str) -> Option<(usize, &str)> {
        let e = self.editor.as_mut()?;
        e.replace(text).then_some((e.control, e.value.as_str()))
    }
    /// Read selected UTF-8 text for the host clipboard.
    pub fn selected_text(&self) -> &str {
        self.editor.as_ref().map_or("", |e| &e.value[e.selection()])
    }
    /// Indicate whether the focused editor has an uncommitted IME composition.
    pub fn has_text_composition(&self) -> bool {
        self.editor.as_ref().is_some_and(|e| {
            !e.composition.is_empty()
                && self
                    .focus
                    .is_some_and(|i| self.source_button(i) == e.control)
        })
    }
    /// Stage IME preedit text until the host commits or cancels the composition.
    pub fn compose_text(&mut self, text: &str) {
        if let Some(e) = &mut self.editor {
            e.line.dirty = true;
            e.composition.clear();
            e.composition.push_str(text);
        }
    }
    /// Measure the focused field and honor a pending click or pointer drag before painting.
    pub fn layout_text_input(
        &mut self,
        page: &Page<'_>,
        source: usize,
        size: u16,
        p: &mut impl Painter,
    ) -> Result<(), String> {
        let Some(live) = self.focus.filter(|i| self.source_button(*i) == source) else {
            return Ok(());
        };
        let Some(rect) = self
            .button_node(page, live)
            .and_then(|n| self.viewport_box(n))
        else {
            return Ok(());
        };
        let hit = self.text_pointer.take();
        let Some(e) = self.editor.as_mut() else {
            return Ok(());
        };
        let value = if e.composition.is_empty() {
            std::borrow::Cow::Borrowed(e.value.as_str())
        } else {
            std::borrow::Cow::Owned(e.display().0.into_owned())
        };
        e.line.measure(p, size, &value)?;
        if let Some((x, extend)) = hit.filter(|_| e.composition.is_empty()) {
            e.caret = e.line.byte_at(x.saturating_sub(rect[0]));
            if !extend {
                e.anchor = e.caret;
            }
        }
        let caret = if e.composition.is_empty() {
            e.caret
        } else {
            e.selection().start + e.composition.len()
        };
        e.line.reveal(caret, rect[2]);
        Ok(())
    }
    /// Draw text, selection, and caret under one clip, scrolling the line to keep the caret visible.
    #[allow(clippy::too_many_arguments)]
    pub fn paint_text_input(
        &self,
        live: usize,
        p: &mut impl Painter,
        b: [i32; 4],
        size: u16,
        rgb: u32,
        value: &str,
        placeholder: &str,
    ) -> Result<(), String> {
        let [x, y, w, h] = b;
        let y = y + (h - i32::from(size)) / 2;
        let editor = self
            .editor
            .as_ref()
            .filter(|e| self.focus == Some(live) && e.control == self.source_button(live));
        let Some(e) = editor else {
            return p.ellipsized(
                (x, y, w.max(0) as u32),
                Face::Sans,
                size,
                rgb,
                if value.is_empty() { placeholder } else { value },
            );
        };
        let sel = e.selection();
        let (composed, caret) = e.display();
        let advance = e.line.x(caret);
        let origin = x.saturating_sub(e.line.scroll);
        p.with_clip(b, |p| {
            if !sel.is_empty() && e.composition.is_empty() {
                let start = e.line.x(sel.start);
                let end = e.line.x(sel.end);
                p.rect(
                    origin + start,
                    y,
                    (end - start).max(0) as u32,
                    size.into(),
                    0x365e89,
                )?;
            }
            if composed.is_empty() {
                p.ellipsized((x, y, w as u32), Face::Sans, size, rgb, placeholder)?;
            } else {
                let visible = e.line.visible(w);
                let left = origin.saturating_add(e.line.x(visible.start));
                p.text(left, y, Face::Sans, size, rgb, &composed[visible])?;
            }
            p.rect(origin + advance, y, 1, size.into(), rgb)
        })
    }
}
