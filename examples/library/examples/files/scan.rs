//! Read regular file names and byte sizes on the worker thread, retaining filesystem identities.
use std::{ffi::OsString, fs, io, path::Path};

/// Take a sorted snapshot of the immediate regular files in the supplied directory.
pub(super) fn read(folder: &Path) -> io::Result<Vec<(OsString, u64)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            files.push((entry.file_name(), entry.metadata()?.len()));
        }
    }
    files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}
