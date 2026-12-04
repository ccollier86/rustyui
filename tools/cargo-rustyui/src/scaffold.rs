//! Select an application or kit scaffold and provide the fixed-layout counter template.
mod kit;
mod output;
mod responsive;
use super::Result;
use std::path::Path;
const BUILD: &str = include_str!("../../../examples/counter/build.rs");
const MAIN: &str = include_str!("../../../examples/counter/src/main.rs");
const TESTS: &str = include_str!("../../../examples/counter/src/tests.rs");
const VIEW: &str = include_str!("../../../examples/counter/views/home.html");
const THEME: &str = include_str!("../../../examples/counter/views/theme.css");

pub(super) enum Kind {
    Fixed,
    Responsive,
    Kit,
}

/// Write a runnable project into a new directory, cleaning just the files created if a write fails.
pub(super) fn create(dest: &Path, checkout: Option<&Path>, kind: Kind) -> Result<()> {
    let name = dest
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("expected a new package directory")?;
    if !name.starts_with(|c: char| c.is_ascii_lowercase())
        || !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    {
        return Err("choose a package name starting with a lowercase letter and using letters, digits, - or _".into());
    }
    let default = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = checkout
        .unwrap_or(&default)
        .canonicalize()
        .map_err(|e| format!("locate the RustyUI checkout with --library: {e}"))?;
    match kind {
        Kind::Kit => return kit::create(dest, name, &root),
        Kind::Responsive => return responsive::create(dest, name, &root),
        Kind::Fixed => {}
    }
    let kit = root.join("crates/rustyui-kit");
    let sdl = root.join("crates/rustyui-sdl2");
    for p in [&kit, &sdl] {
        if !p.join("Cargo.toml").is_file() {
            return Err(format!("missing {} in RustyUI checkout", p.display()).into());
        }
    }
    let kit = serde_json::to_string(kit.to_str().ok_or("checkout path requires UTF-8")?)?;
    let sdl = serde_json::to_string(sdl.to_str().ok_or("checkout path requires UTF-8")?)?;
    let manifest=format!("# Standalone native UI application and its build-only HTML kit.\n[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.88\"\n\n[workspace]\n\n[dependencies]\nrustyui-sdl2 = {{ path = {sdl} }}\n\n[build-dependencies]\nrustyui-kit = {{ path = {kit} }}\n");
    output::write(
        dest,
        &["src", "views"],
        &[
            ("Cargo.toml", manifest.as_str()),
            ("build.rs", BUILD),
            ("src/main.rs", MAIN),
            ("src/tests.rs", TESTS),
            ("views/home.html", VIEW),
            ("views/theme.css", THEME),
            (".gitignore", "# Local Cargo build output.\n/target/\n"),
        ],
    )?;
    println!(
        "Created {}. Run cargo run in that directory.",
        dest.display()
    );
    Ok(())
}
