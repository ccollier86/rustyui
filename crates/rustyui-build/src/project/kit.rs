//! Generate a deterministic inventory of a Cargo kit's component files for inclusion on the build host.
use super::{discovery, Result};
use crate::components::Sources;
use std::{
    env,
    fmt::Write,
    fs,
    path::{Component, Path},
};

/// Discover manifest-relative HTML components and embed them in the kit through component_library!().
pub fn export_components(directory: impl AsRef<Path>) -> Result<()> {
    let directory = directory.as_ref();
    if !directory
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
        || directory.as_os_str().is_empty()
    {
        return Err("use a component directory relative to the kit's Cargo.toml".into());
    }
    let manifest = std::path::PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").ok_or("a kit needs CARGO_MANIFEST_DIR")?,
    );
    let root = manifest.join(directory);
    println!("cargo::rerun-if-changed={}", root.display());
    let mut members = Sources::new();
    for item in discovery::html_files(&root, None)? {
        let path = directory.join(item);
        discovery::register(&mut members, discovery::stem(&path)?, &path, String::new())?;
    }
    let mut rust =
        String::from("// Generated component inventory embedded in this Cargo kit.\n&[\n");
    for (tag, (path, _)) in members {
        let parts: Vec<_> = path
            .iter()
            .map(|part| part.to_str().ok_or("kit paths must be UTF-8"))
            .collect::<std::result::Result<_, _>>()?;
        writeln!(
            rust,
            "    __rustyui_component!({tag:?}, {:?}),",
            parts.join("/")
        )?;
    }
    rust.push_str("]\n");
    let out =
        std::path::PathBuf::from(env::var_os("OUT_DIR").ok_or("a kit needs Cargo's OUT_DIR")?)
            .join("rustyui-kit.rs");
    if fs::read(&out).ok().as_deref() != Some(rust.as_bytes()) {
        fs::write(out, rust)?;
    }
    Ok(())
}

/// Include all components discovered by export_components in a kit's build script.
#[macro_export]
macro_rules! component_library {
    () => {{
        #[allow(unused_imports)]
        use $crate::component as __rustyui_component;
        include!(concat!(env!("OUT_DIR"), "/rustyui-kit.rs"))
    }};
}
