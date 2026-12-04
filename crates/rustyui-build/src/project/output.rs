//! Publish complete generated files and retire only page outputs tracked by the prior build.
use super::Result;
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write},
    path::{Component, Path},
    sync::atomic::{AtomicU64, Ordering},
};

/// Replace one changed file using a sibling temporary file on the same filesystem.
fn replace(path: &Path, data: &str) -> io::Result<()> {
    if fs::read(path).ok().as_deref() == Some(data.as_bytes()) {
        return Ok(());
    }
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = path.parent().expect("generated path has a parent");
    fs::create_dir_all(dir)?;
    let (temp, mut file) = loop {
        let seq = NEXT.fetch_add(1, Ordering::Relaxed);
        let temp = dir.join(format!(".rustyui-{}-{seq}.tmp", std::process::id()));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            Ok(file) => break (temp, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = file.write_all(data.as_bytes());
    drop(file);
    let result = result.and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        fs::remove_file(temp)?;
    }
    result
}

/// Validate previously recorded page paths before removing outputs for renamed or deleted views.
fn page_path(name: &str) -> bool {
    let path = Path::new(name);
    path.starts_with("pages")
        && path.components().all(|p| matches!(p, Component::Normal(_)))
        && matches!(
            path.extension().and_then(|x| x.to_str()),
            Some("rs" | "html")
        )
}

/// Publish checked pages before their Rust module index, then update the generated-file inventory.
pub(super) fn publish(dir: &Path, pages: &[(String, String)], index: &str) -> Result<()> {
    let inventory = dir.join("pages.list");
    let previous = match fs::read_to_string(&inventory) {
        Ok(previous) => previous,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.into()),
    };
    if let Some(invalid) = previous.lines().find(|p| !page_path(p)) {
        return Err(format!(
            "{}: invalid generated page path '{invalid}'",
            inventory.display()
        )
        .into());
    }
    let current: BTreeSet<_> = pages.iter().map(|(name, _)| name.as_str()).collect();
    for (name, text) in pages {
        replace(&dir.join(name), text)?;
    }
    replace(&dir.join("views.rs"), index)?;
    for name in previous.lines().filter(|name| !current.contains(name)) {
        match fs::remove_file(dir.join(name)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
            _ => (),
        }
    }
    let names: Vec<_> = current.into_iter().collect();
    Ok(replace(&inventory, &names.join("\n"))?)
}
