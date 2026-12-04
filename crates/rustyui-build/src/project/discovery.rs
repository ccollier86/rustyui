//! Discover application sources and diagnose conflicting component registrations.
use super::Result;
use crate::components::Sources;
use std::{
    fs,
    path::{Path, PathBuf},
};
/// Read a portable filename stem for a view or component.
pub(super) fn stem(path: &Path) -> Result<&str> {
    path.file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("{}: expected UTF-8 filename", path.display()).into())
}

/// Register a component once, diagnosing misspelled and ambiguous custom element names.
pub(super) fn register(sources: &mut Sources, name: &str, path: &Path, html: String) -> Result<()> {
    if !name.contains('-')
        || !name.starts_with(|c: char| c.is_ascii_lowercase())
        || !name.split('-').all(|s| {
            !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
    {
        return Err(format!(
            "{}: component names use lowercase hyphenated tags, found '{name}'",
            path.display()
        )
        .into());
    }
    if let Some((prev, _)) = sources.insert(name.into(), (path.into(), html)) {
        return Err(format!(
            "duplicate component <{name}> in {} and {}",
            prev.display(),
            path.display()
        )
        .into());
    }
    Ok(())
}

/// Walk real directories in deterministic order; paths returned are relative to the root.
pub(super) fn html_files(root: &Path, skip: Option<&Path>) -> Result<Vec<PathBuf>> {
    let mut pending = vec![root.to_owned()];
    let mut files = Vec::new();
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() && Some(path.as_path()) != skip {
                pending.push(path);
            } else if kind.is_file() && path.extension().is_some_and(|s| s == "html") {
                files.push(path.strip_prefix(root)?.to_owned());
            }
        }
    }
    files.sort();
    Ok(files)
}
