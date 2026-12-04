//! Keep the folder snapshot, selected file and pending refresh in a Rust-owned model.
use super::{scan, view};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    io,
    path::PathBuf,
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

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

type Snapshot = io::Result<Vec<(OsString, u64)>>;

pub(super) struct Folder {
    path: PathBuf,
    pub rows: Vec<FileRow>,
    pub status: String,
    selected: Option<u64>,
    next_id: u64,
    worker: Option<JoinHandle<Snapshot>>,
    pub next_check: Option<Instant>,
}

impl Folder {
    /// Start loading a directory while leaving the native window available for input.
    pub fn open(path: PathBuf) -> Self {
        let mut folder = Self {
            path,
            rows: Vec::new(),
            status: String::new(),
            selected: None,
            next_id: 0,
            worker: None,
            next_check: None,
        };
        folder.refresh();
        folder
    }

    /// Start one read-only worker. Repeated Refresh presses share the outstanding request.
    fn refresh(&mut self) -> bool {
        if self.worker.is_some() {
            return false;
        }
        let path = self.path.clone();
        match thread::Builder::new()
            .name("folder-read".into())
            .spawn(move || scan::read(&path))
        {
            Ok(worker) => {
                self.worker = Some(worker);
                self.status = "Reading folder…".into();
                self.next_check = Some(Instant::now());
            }
            Err(e) => self.status = format!("Could not start folder read: {e}"),
        }
        true
    }

    /// Poll only during a pending read and publish a complete snapshot on the window thread.
    pub fn tick(&mut self, now: Instant) -> bool {
        let Some(worker) = &self.worker else {
            return false;
        };
        if !worker.is_finished() {
            self.next_check = Some(now + Duration::from_millis(25));
            return false;
        }
        self.next_check = None;
        let result = self
            .worker
            .take()
            .expect("worker checked above")
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("folder worker stopped")));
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
