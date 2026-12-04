//! Locate the active Cargo package and its exact generated page inventory.
use super::Result;
use serde_json::Value;
use std::{
    env, fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub(super) struct Output {
    dir: PathBuf,
    pub names: Vec<String>,
}

/// Select an explicitly requested workspace member or infer the package containing the current directory.
fn package<'a>(metadata: &'a Value, name: Option<&str>) -> Result<&'a Value> {
    let packages = metadata["packages"]
        .as_array()
        .ok_or("Cargo did not report packages")?;
    let cwd = env::current_dir()?.canonicalize()?;
    if let Some(name) = name {
        return packages
            .iter()
            .find(|p| p["name"] == name)
            .ok_or_else(|| format!("unknown package '{name}'").into());
    }
    let containing = packages
        .iter()
        .filter_map(|p| Some((Path::new(p["manifest_path"].as_str()?).parent()?, p)))
        .filter(|(dir, _)| cwd.starts_with(dir))
        .max_by_key(|(dir, _)| dir.components().count());
    if let Some((_, p)) = containing {
        return Ok(p);
    }
    if let [p] = packages.as_slice() {
        return Ok(p);
    }
    let names: Vec<_> = packages.iter().filter_map(|p| p["name"].as_str()).collect();
    Err(format!("choose a workspace member with -p ({})", names.join(", ")).into())
}
impl Output {
    /// Ask Cargo to check the app using its own build script, features and kit registrations.
    pub fn build(name: Option<&str>) -> Result<Self> {
        let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let metadata = Command::new(&cargo)
            .args(["metadata", "--no-deps", "--format-version", "1"])
            .stderr(Stdio::inherit())
            .output()?;
        if !metadata.status.success() {
            return Err("cargo metadata failed".into());
        }
        let metadata = serde_json::from_slice(&metadata.stdout)?;
        let p = package(&metadata, name)?;
        let name = p["name"].as_str().ok_or("missing package name")?;
        let result = Command::new(cargo)
            .args([
                "check",
                "-p",
                name,
                "--message-format=json-render-diagnostics",
            ])
            .stderr(Stdio::inherit())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut child = result;
        let reader = BufReader::new(child.stdout.take().expect("piped Cargo stdout"));
        let mut output = None;
        for line in reader.lines() {
            let line = line?;
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                if v["reason"] == "build-script-executed" && v["package_id"] == p["id"] {
                    output = v["out_dir"].as_str().map(|s| Path::new(s).join("rustyui"));
                }
            }
        }
        if !child.wait()?.success() {
            return Err(format!("could not check {name}").into());
        }
        let dir = output
            .ok_or_else(|| format!("'{name}' needs a build.rs that compiles RustyUI views"))?;
        let inventory=fs::read_to_string(dir.join("pages.list")).map_err(|_|format!("'{name}' produced no views; use rustyui_kit::build() or rustyui_build::Views in build.rs"))?;
        let names = inventory
            .lines()
            .filter_map(|s| {
                s.strip_prefix("pages/")?
                    .strip_suffix(".html")
                    .map(str::to_owned)
            })
            .collect();
        Ok(Self { dir, names })
    }
    /// Resolve an explicitly named page or choose the only page in a single-view app.
    pub fn file(&self, view: Option<&str>, ext: &str) -> Result<PathBuf> {
        let name = match (view, self.names.as_slice()) {
            (Some(name), _) if self.names.iter().any(|s| s == name) => name,
            (None, [name]) => name.as_str(),
            _ => return Err(format!("choose a view from: {}", self.names.join(", ")).into()),
        };
        Ok(self.dir.join("pages").join(name).with_extension(ext))
    }
}
/// Open an absolute HTML file with the platform's default browser without invoking a shell.
pub(super) fn open_preview(path: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("open");
    #[cfg(target_os = "windows")]
    let mut cmd = Command::new("explorer.exe");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut cmd = Command::new("xdg-open");
    if !cmd.arg(path).status()?.success() {
        return Err("could not open the HTML preview".into());
    }
    Ok(())
}
