//! Keep the folder snapshot, selected file and pending refresh in a Rust-owned model.
use super::{scan, view};
use std::{collections::BTreeMap, ffi::OsString, io, path::PathBuf, thread};

pub(super) struct FileRow {
    filename: OsString,
    id: u64,
    label: String,
    size: String,
}

impl view::FilesRow for FileRow {
    /// Return the same ID while this file remains in consecutive snapshots.
    fn id(&self) -> u64 {
        self.id
    }
    /// Borrow the display name without transferring filesystem ownership to the UI.
    fn name(&self) -> &str {
        &self.label
    }
    /// Borrow the human-readable byte count.
    fn size(&self) -> &str {
        &self.size
    }
}

pub(super) type Snapshot = io::Result<Vec<(OsString, u64)>>;

pub(super) struct Folder {
    path: PathBuf,
    pub rows: Vec<FileRow>,
    pub status: String,
    selected: Option<u64>,
    next_id: u64,
    pub sender: Option<rustyui_sdl2::UiSender<Snapshot>>,
    pending: bool,
}

impl Folder {
    /// Construct an idle folder model before the host supplies its sender.
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            rows: Vec::new(),
            status: String::new(),
            selected: None,
            next_id: 0,
            sender: None,
            pending: false,
        }
    }

    /// Request one snapshot through the sender installed during host startup.
    pub fn refresh(&mut self) -> bool {
        let Some(sender) = self.sender.clone() else {
            return false;
        };
        self.request(move |snapshot| {
            let _ = sender.send(snapshot);
        })
    }

    /// Read on a worker and deliver its complete result to the supplied UI or test inbox.
    pub fn request(&mut self, deliver: impl FnOnce(Snapshot) + Send + 'static) -> bool {
        if self.pending {
            return false;
        }
        let path = self.path.clone();
        match thread::Builder::new()
            .name("folder-read".into())
            .spawn(move || deliver(scan::read(&path)))
        {
            Ok(_) => {
                self.pending = true;
                self.status = "Reading folder…".into();
            }
            Err(e) => self.status = format!("Could not start folder read: {e}"),
        }
        true
    }

    /// Apply one delivered snapshot on the window thread and release the pending request.
    pub fn finish(&mut self, result: Snapshot) -> bool {
        if !std::mem::take(&mut self.pending) {
            return false;
        }
        match result {
            Ok(files) => self.replace(files),
            Err(e) => self.status = format!("Could not read {}: {e}", self.path.display()),
        }
        true
    }

    /// Preserve row identity by filename, replace the old snapshot and clear a removed selection.
    fn replace(&mut self, files: Vec<(OsString, u64)>) {
        let existing: BTreeMap<_, _> = self.rows.drain(..).map(|r| (r.filename, r.id)).collect();
        for (filename, bytes) in files {
            let id = existing.get(&filename).copied().unwrap_or_else(|| {
                self.next_id += 1;
                self.next_id
            });
            self.rows.push(FileRow {
                id,
                label: filename.to_string_lossy().into_owned(),
                filename,
                size: format!("{bytes} bytes"),
            });
        }
        if !self.rows.iter().any(|r| Some(r.id) == self.selected) {
            self.selected = None;
        }
        self.status = match self.rows.len() {
            0 => "Folder is empty".into(),
            1 => "1 file".into(),
            n => format!("{n} files"),
        };
    }

    /// Apply a generated button action and report whether the displayed model changed.
    pub fn apply(&mut self, action: view::Action) -> bool {
        match action {
            view::Action::Refresh => self.refresh(),
            view::Action::Select { key }
                if self.selected != Some(key) && self.rows.iter().any(|r| r.id == key) =>
            {
                self.selected = Some(key);
                true
            }
            _ => false,
        }
    }

    /// Supply the selected filename, or the initial selection prompt.
    pub fn selection(&self) -> &str {
        self.rows
            .iter()
            .find(|r| Some(r.id) == self.selected)
            .map_or("Select a file", |r| r.label.as_str())
    }
}
