//! Check the documented folder workflow against real file metadata, including refresh and scan failure.
use super::{
    model::Folder,
    view::{Action, FilesRow},
};
use std::{
    path::Path,
    time::{Duration, Instant},
};

/// Drive the example's scheduled checks until the worker publishes its result or the test times out.
fn finish(folder: &mut Folder) {
    let timeout = Instant::now() + Duration::from_secs(5);
    while let Some(deadline) = folder.next_check {
        assert!(Instant::now() < timeout, "directory read timed out");
        std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
        folder.tick(Instant::now());
    }
}

#[test]
/// Load real names, select a file, refresh and recover its stable key after the worker finishes.
fn read_select_refresh_and_go_idle() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("views");
    let mut folder = Folder::open(path);
    assert!(!folder.apply(Action::Refresh));
    finish(&mut folder);
    let file = folder
        .rows
        .iter()
        .find(|row| row.name() == "queue.html")
        .unwrap();
    let id = file.id();
    assert_eq!(
        file.size(),
        format!("{} bytes", include_bytes!("../../views/queue.html").len())
    );
    assert!(folder.apply(Action::Select { key: id }));
    assert!(folder.apply(Action::Refresh));
    finish(&mut folder);
    assert_eq!(folder.selection(), "queue.html");
    assert_eq!(
        folder
            .rows
            .iter()
            .find(|r| r.name() == "queue.html")
            .unwrap()
            .id(),
        id
    );
    assert!(!folder.tick(Instant::now()));
}

#[test]
/// A failed read reports the filesystem error and stops the timer.
fn missing_directory_reaches_an_idle_error_state() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("views/queue.html/child");
    let mut folder = Folder::open(path);
    finish(&mut folder);
    assert!(folder.status.starts_with("Could not read "));
    assert!(folder.rows.is_empty());
    assert!(folder.next_check.is_none());
}
