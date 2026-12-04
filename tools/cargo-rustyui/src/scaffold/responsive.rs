//! Scaffold a complete responsive native app with its own reusable Cargo component kit.
use super::{kit, output};
use crate::Result;
use std::path::Path;

const MAIN: &str = include_str!("../../../../examples/library/src/bin/cue-queue.rs");
const PAGE: &str = include_str!("../../../../examples/library/views/queue.html");
const LOCAL: &str = include_str!("../../../../examples/library/views/components/cue-card.html");
const GRID: &str = include_str!("../../../../examples/library/views/components/cue-queue.html");
const DATA: &str = include_str!("../../../../examples/library/views/queue.preview.json");
const MODEL: &str = include_str!("../../../../examples/library/src/bin/queue/model.rs");
const BUILD: &str = include_str!("../../../../examples/library/build.rs");
const TESTS: &str = include_str!("../../../../examples/library/src/bin/queue/tests.rs");
const WINDOW_TEST: &str = include_str!("../../../../examples/library/src/bin/queue/window_test.rs");

/// Write both packages and their native resize and interaction tests under a new application directory.
pub(super) fn create(dest: &Path, name: &str, checkout: &Path) -> Result<()> {
    let path = |package: &str| -> Result<String> {
        let path = checkout.join("crates").join(package);
        if !path.join("Cargo.toml").is_file() {
            return Err(format!("missing {} in RustyUI checkout", path.display()).into());
        }
        Ok(serde_json::to_string(
            path.to_str().ok_or("checkout path requires UTF-8")?,
        )?)
    };
    let host = path("rustyui-sdl2")?;
    let builtin = path("rustyui-kit")?;
    let manifest = format!("# Native responsive Rust application and its design kit.\n[package]\nname = {name:?}\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.88\"\n\n[workspace]\nexclude = [\"ui-kit\"]\n\n[dependencies]\nrustyui-sdl2 = {{ path = {host}, features = [\"responsive\"] }}\n\n[build-dependencies]\nrustyui-kit = {{ path = {builtin} }}\nstudio-kit = {{ path = \"ui-kit\" }}\n\n[dev-dependencies]\nsdl2 = {{ version = \"=0.38.0\", features = [\"use-pkgconfig\"] }}\n");
    let kit_manifest = kit::manifest("studio-kit", checkout)?;
    output::write(
        dest,
        &[
            "src",
            "src/queue",
            "views",
            "views/components",
            "ui-kit",
            "ui-kit/src",
            "ui-kit/components",
        ],
        &[
            ("Cargo.toml", &manifest),
            ("build.rs", BUILD),
            ("src/main.rs", MAIN),
            ("src/queue/tests.rs", TESTS),
            ("src/queue/window_test.rs", WINDOW_TEST),
            ("src/queue/model.rs", MODEL),
            ("views/queue.html", PAGE),
            ("views/queue.preview.json", DATA),
            ("views/components/cue-queue.html", GRID),
            ("views/components/cue-card.html", LOCAL),
            ("ui-kit/Cargo.toml", &kit_manifest),
            ("ui-kit/build.rs", kit::BUILD),
            ("ui-kit/src/lib.rs", kit::LIB),
            ("ui-kit/components/action-card.html", kit::CARD),
            (
                ".gitignore",
                "# Local Cargo output in either package.\ntarget/\n",
            ),
        ],
    )?;
    println!("Created {}. Run cargo run there. Edit views/queue.html, connect your model in src/queue/model.rs, or add reusable tags under ui-kit/components/.",dest.display());
    Ok(())
}
