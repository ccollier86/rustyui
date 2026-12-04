//! Own the editable set list, its stable cue identities and the current selection.
use super::queue;

const LIBRARY: &[(&str, &str)] = &[
    ("Midnight Transit", "Stereo mix · 03:42"),
    ("Still Air", "Room tone · 01:08"),
    ("Long Return", "Field recording · 02:16"),
    ("Night Signal", "Ambient loop · 04:20"),
    ("Glass Birds", "Live session · 02:38"),
    ("North Window", "Piano solo · 03:12"),
];

pub(super) struct Cue {
    pub id: u64,
    pub title: String,
    pub detail: String,
}

impl queue::CuesRow for Cue {
    /// Return the application's persistent cue identity.
    fn id(&self) -> u64 {
        self.id
    }
    /// Borrow the title directly from the domain model.
    fn title(&self) -> &str {
        &self.title
    }
    /// Borrow the current mix information.
    fn detail(&self) -> &str {
        &self.detail
    }
}

#[derive(Default)]
pub(super) struct SetList {
    pub cues: Vec<Cue>,
    pub selected: Option<u64>,
    next: u64,
}

impl SetList {
    /// Seed a set with three cues and select the first one.
    pub fn demo() -> Self {
        let mut set = Self::default();
        for _ in 0..3 {
            set.apply(queue::Action::Add);
        }
        set.selected = Some(set.cues[0].id);
        set
    }

    /// Apply an authored action, returning whether the current view changed.
    pub fn apply(&mut self, action: queue::Action) -> bool {
        match action {
            queue::Action::Add => {
                let (title, detail) = LIBRARY[(self.next % LIBRARY.len() as u64) as usize];
                self.next += 1;
                self.cues.push(Cue {
                    id: self.next,
                    title: title.into(),
                    detail: detail.into(),
                });
                self.selected = Some(self.next);
            }
            queue::Action::Reverse if self.cues.len() > 1 => self.cues.reverse(),
            queue::Action::Remove => {
                let Some(index) = self
                    .cues
                    .iter()
                    .position(|cue| Some(cue.id) == self.selected)
                else {
                    return false;
                };
                self.cues.remove(index);
                self.selected = self
                    .cues
                    .get(index)
                    .or_else(|| self.cues.last())
                    .map(|cue| cue.id);
            }
            queue::Action::Select { key }
                if self.selected != Some(key) && self.cues.iter().any(|cue| cue.id == key) =>
            {
                self.selected = Some(key)
            }
            _ => return false,
        }
        true
    }

    /// Borrow the selected cue title or describe how to populate an empty set.
    pub fn selected_title(&self) -> &str {
        self.cues
            .iter()
            .find(|cue| Some(cue.id) == self.selected)
            .map_or("Add a cue to start your set", |cue| cue.title.as_str())
    }
}
