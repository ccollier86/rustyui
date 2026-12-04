//! Keep a single-line editing session in UTF-8 with grapheme-safe caret and selection boundaries.
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

/// Keyboard navigation and edits understood by native single-line fields.
#[derive(Clone, Copy)]
pub enum TextCommand {
    /// Move by one extended grapheme, extending the selection when requested.
    Move {
        /// Move toward the start.
        left: bool,
        /// Keep the original selection anchor.
        extend: bool,
    },
    /// Move to a line boundary.
    Edge {
        /// Move to the end.
        end: bool,
        /// Keep the original selection anchor.
        extend: bool,
    },
    /// Select the complete field.
    SelectAll,
    /// Remove the selection or one adjacent grapheme.
    Delete {
        /// Remove the previous grapheme.
        backward: bool,
    },
}

pub(crate) struct Session {
    pub control: usize,
    pub value: String,
    pub caret: usize,
    pub anchor: usize,
    pub line: crate::entry_line::Line,
    pub composition: String,
}
impl Session {
    /// Start at the end of a freshly focused, application-owned value.
    pub fn new(control: usize, value: &str) -> Self {
        Self {
            control,
            value: value.into(),
            caret: value.len(),
            anchor: value.len(),
            line: Default::default(),
            composition: String::new(),
        }
    }
    /// Return the selected half-open byte interval.
    pub fn selection(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }
    /// Locate the previous or next complete grapheme boundary.
    fn neighbor(&self, left: bool) -> usize {
        if left {
            self.value[..self.caret]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(i, _)| i)
        } else {
            self.caret
                + self.value[self.caret..]
                    .graphemes(true)
                    .next()
                    .map_or(0, str::len)
        }
    }
    /// Replace a selection with committed single-line text, normalizing the resulting caret boundary.
    pub fn replace(&mut self, text: &str) -> bool {
        let selection = self.selection();
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        if !self.composition.is_empty() {
            self.line.dirty = true;
            self.composition.clear();
        }
        if selection.is_empty() && text.is_empty() {
            return false;
        }
        let changed = self.value[selection.clone()] != text;
        let end = selection.start + text.len();
        self.value.replace_range(selection, &text);
        self.line.dirty = true;
        self.caret = self
            .value
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .find(|i| *i >= end)
            .unwrap_or(self.value.len());
        self.anchor = self.caret;
        changed
    }
    /// Apply navigation or deletion and report whether the Rust model needs a new value.
    pub fn command(&mut self, cmd: TextCommand) -> bool {
        if !self.composition.is_empty() {
            self.line.dirty = true;
            self.composition.clear();
        }
        let sel = self.selection();
        let (at, extend) = match cmd {
            TextCommand::SelectAll => {
                self.anchor = 0;
                self.caret = self.value.len();
                return false;
            }
            TextCommand::Delete { backward } => {
                if sel.is_empty() {
                    self.anchor = self.neighbor(backward);
                }
                return self.replace("");
            }
            TextCommand::Move { left, extend } => (
                if !extend && !sel.is_empty() {
                    if left {
                        sel.start
                    } else {
                        sel.end
                    }
                } else {
                    self.neighbor(left)
                },
                extend,
            ),
            TextCommand::Edge { end, extend } => (if end { self.value.len() } else { 0 }, extend),
        };
        self.caret = at;
        if !extend {
            self.anchor = at;
        }
        false
    }
}

impl Session {
    /// Present preedit text in place of the selection without publishing a model edit.
    pub fn display(&self) -> (std::borrow::Cow<'_, str>, usize) {
        if self.composition.is_empty() {
            (self.value.as_str().into(), self.caret)
        } else {
            let sel = self.selection();
            let caret = sel.start + self.composition.len();
            let mut value = self.value.clone();
            value.replace_range(sel, &self.composition);
            (value.into(), caret)
        }
    }
}
