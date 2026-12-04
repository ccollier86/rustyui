//! Check the documented folder workflow against real file metadata, including refresh and scan failure.
use super::{
    model::Folder,
    view::{Action, FilesRow},
};
use std::{path::Path, sync::mpsc, time::Duration};

/// Wait for one real worker result, rejecting duplicate refreshes while the read is outstanding.
fn refresh(folder: &mut Folder) {
    let (tx, rx) = mpsc::channel();
    assert!(folder.request(move |data| tx.send(data).unwrap()));
    assert!(!folder.request(|_| panic!("duplicate request")));
    assert!(folder.finish(rx.recv_timeout(Duration::from_secs(5)).unwrap()));
}

#[test]
/// Load real names, select a file, refresh and recover its stable key after the worker finishes.
fn read_select_refresh_and_go_idle() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("views");
    let mut folder = Folder::new(path);
    refresh(&mut folder);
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
    refresh(&mut folder);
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
    assert!(!folder.finish(Ok(Vec::new())));
}

#[test]
/// A failed read reports the filesystem error and returns the model to idle.
fn missing_directory_reaches_an_idle_error_state() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("views/queue.html/child");
    let mut folder = Folder::new(path);
    refresh(&mut folder);
    assert!(folder.status.starts_with("Could not read "));
    assert!(folder.rows.is_empty());
    assert!(!folder.finish(Ok(Vec::new())));
}
