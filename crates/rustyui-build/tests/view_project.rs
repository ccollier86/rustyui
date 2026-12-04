//! Exercise the public directory build API through page edits, errors, renames and kit conflicts.
use rustyui_build::{ComponentSource, Views};
use std::{fs, path::PathBuf, time::SystemTime};

struct Fixture(PathBuf, String);

impl Fixture {
    /// Create a uniquely owned project under the caller's temporary directory.
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let owner = format!("rustyui-views-{}-{nanos}", std::process::id());
        let path = std::env::temp_dir().join(&owner);
        fs::create_dir(&path).unwrap();
        fs::write(path.join(".rustyui-owner"), &owner).unwrap();
        Self(path, owner)
    }
}
impl Drop for Fixture {
    /// Remove only this test's generated project, including on assertion failure.
    fn drop(&mut self) {
        if !self.0.is_symlink()
            && fs::read_to_string(self.0.join(".rustyui-owner"))
                .ok()
                .as_ref()
                == Some(&self.1)
        {
            fs::remove_dir_all(&self.0).expect("remove owned fixture");
        }
    }
}

#[test]
/// Preserve the previous output after a bad edit and retire only generated files after a rename.
fn nested_pages_and_rebuilds() {
    let fixture = Fixture::new();
    let views = fixture.0.join("views");
    fs::create_dir_all(views.join("settings")).unwrap();
    let page = views.join("settings/audio.html");
    let good = "<main data-viewport='12x12'><p>Hi</p></main>";
    fs::write(&page, good).unwrap();
    let builder = Views::new(&views);
    let output = fixture.0.join("build");
    builder.build_to(&output).unwrap();
    let generated = output.join("rustyui");
    let old = generated.join("pages/settings/audio.rs");
    let previous = fs::read(&old).unwrap();
    fs::write(generated.join("pages/owned-by-caller.rs"), "keep").unwrap();
    fs::write(&page, "<main>").unwrap();
    assert!(builder.build_to(&output).is_err());
    assert_eq!(fs::read(&old).unwrap(), previous);
    fs::write(&page, good).unwrap();
    fs::rename(page, views.join("settings/sound.html")).unwrap();
    builder.build_to(&output).unwrap();
    assert!(!old.exists());
    assert!(!generated.join("pages/settings/audio.html").exists());
    let renamed = fs::read_to_string(generated.join("pages/settings/sound.rs")).unwrap();
    let previous = String::from_utf8(previous).unwrap();
    assert!(previous.contains("title: \"audio\""));
    assert_eq!(
        renamed,
        previous.replace("title: \"audio\"", "title: \"sound\"")
    );
    assert!(generated.join("pages/owned-by-caller.rs").is_file());
    assert!(fs::read_to_string(generated.join("views.rs"))
        .unwrap()
        .contains("pub mod sound"));
    assert!(builder.build_to(&views).is_err());
}

#[test]
/// A local definition colliding with a kit identifies both source locations.
fn duplicate_tag_names_are_diagnosed() {
    static PARTS: &[ComponentSource] = &[ComponentSource {
        tag: "ui-thing",
        path: "kit/thing.html",
        html: "<template><div/></template>",
    }];
    let fixture = Fixture::new();
    let views = fixture.0.join("views");
    fs::create_dir_all(views.join("components")).unwrap();
    fs::write(views.join("components/ui-thing.html"), PARTS[0].html).unwrap();
    let err = Views::new(views)
        .library(PARTS)
        .build_to(&fixture.0.join("out"))
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("kit/thing.html") && err.contains("components/ui-thing.html"),
        "{err}"
    );
}
