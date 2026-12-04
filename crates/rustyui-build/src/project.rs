//! Discover application views, local components and Cargo-provided component libraries.
mod discovery;
mod kit;
pub use kit::export_components;
mod modules;
mod output;
mod routes;
use crate::components::{self, Sources, Theme};
use discovery::{html_files, register, stem};
use modules::Module;
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

/// A build-time component exported by a kit. Use the component! macro in the kit's Rust crate.
#[derive(Clone, Copy)]
pub struct ComponentSource {
    /// Registered custom element name.
    pub tag: &'static str,
    /// Source path displayed in compiler diagnostics.
    pub path: &'static str,
    /// Package-local HTML embedded only in the host compiler.
    pub html: &'static str,
}

/// Export a component from a manifest-relative HTML file in a Cargo build dependency.
#[macro_export]
macro_rules! component {
    ($tag:literal, $path:literal) => {
        $crate::ComponentSource {
            tag: $tag,
            path: concat!(env!("CARGO_MANIFEST_DIR"), "/", $path),
            html: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $path)),
        }
    };
}

/// Compile a directory of views with optional component kits. The generated module mirrors its folders.
pub struct Views {
    root: PathBuf,
    libraries: Vec<&'static [ComponentSource]>,
}
type Result<T> = std::result::Result<T, Box<dyn Error>>;
impl Views {
    /// Locate an application's views and its optional components/ and theme.css.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            libraries: Vec::new(),
        }
    }
    /// Register the custom elements exported by an independently maintained kit.
    pub fn library(mut self, components: &'static [ComponentSource]) -> Self {
        self.libraries.push(components);
        self
    }
    /// Write the views module and standalone HTML previews under Cargo's OUT_DIR/rustyui.
    pub fn build(&self) -> Result<()> {
        println!("cargo::rerun-if-changed={}", self.root.display());
        let dir = env::var_os("OUT_DIR").ok_or("Views::build requires Cargo's OUT_DIR")?;
        self.build_to(Path::new(&dir))
    }
    /// Generate into a project-exclusive output/rustyui, validating all views before publishing.
    pub fn build_to(&self, output: &Path) -> Result<()> {
        fs::create_dir_all(output)?;
        let dir = output.canonicalize()?.join("rustyui");
        let root = self
            .root
            .canonicalize()
            .map_err(|e| format!("{}: cannot open views directory: {e}", self.root.display()))?;
        if dir.starts_with(root) {
            return Err("the generated output must be outside the authored views directory".into());
        }
        let mut sources = Sources::new();
        for lib in &self.libraries {
            for part in *lib {
                register(
                    &mut sources,
                    part.tag,
                    Path::new(part.path),
                    part.html.into(),
                )?;
            }
        }
        let locals = self.root.join("components");
        if locals.exists() {
            for file in html_files(&locals, None)? {
                let path = locals.join(&file);
                register(&mut sources, stem(&path)?, &path, crate::read(&path)?)?;
            }
        }
        let theme_path = self.root.join("theme.css");
        let theme_css = if theme_path.exists() {
            crate::read(&theme_path)?
        } else {
            String::new()
        };
        let views = html_files(&self.root, Some(&locals))?;
        if views.is_empty() {
            return Err(format!("{}: no HTML views found", self.root.display()).into());
        }
        let mut index = Module::default();
        let mut routes = routes::Routes::default();
        let mut artifacts = Vec::new();
        for file in views {
            let path = self.root.join(&file);
            let key = index.insert(&file)?;
            let source = crate::read(&path)?;
            let adaptive = roxmltree::Document::parse(&source)
                .ok()
                .is_some_and(|d| d.root_element().has_attribute("data-responsive"));
            let theme = Theme::parse(&theme_path, &theme_css, adaptive)?;
            let samples = components::Samples::for_page(&path)?;
            let (rust, html) =
                components::compile(&path, &source, &sources, &theme, samples.as_ref())?;
            routes.add(&key, &source)?;
            artifacts.push((format!("{key}.rs"), rust));
            artifacts.push((format!("{key}.html"), html));
        }
        output::publish(&dir, &artifacts, &(index.emit("") + &routes.emit()))
    }
}
