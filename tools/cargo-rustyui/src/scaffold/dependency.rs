//! Select one compatible RustyUI source for every package in a generated app or component kit.
use crate::Result;
use std::path::{Path, PathBuf};

/// Update with the public runtime commit tested against the bundled starter sources.
const RUNTIME_REV: &str = "a3362d4ff180b3ea7c30a203f1cbcdf18bfde49e";

pub(super) enum Source {
    Public,
    Checkout(PathBuf),
}

impl Source {
    /// Resolve an explicitly requested checkout before creating any files in the user's project.
    pub(super) fn new(checkout: Option<&Path>) -> Result<Self> {
        match checkout {
            None => Ok(Self::Public),
            Some(path) => path.canonicalize().map(Self::Checkout).map_err(|error| {
                format!("could not open --library {}: {error}", path.display()).into()
            }),
        }
    }

    /// Return TOML dependency fields for a package and diagnose an incomplete checkout.
    pub(super) fn dependency(&self, package: &str) -> Result<String> {
        match self {
            Self::Public => {
                let repository = env!("CARGO_PKG_REPOSITORY");
                Ok(format!("git = {repository:?}, rev = {RUNTIME_REV:?}"))
            }
            Self::Checkout(root) => {
                let path = root.join("crates").join(package);
                if !path.join("Cargo.toml").is_file() {
                    return Err(format!(
                        "missing {package}/Cargo.toml under {}",
                        root.join("crates").display()
                    )
                    .into());
                }
                let quoted =
                    serde_json::to_string(path.to_str().ok_or("checkout path requires UTF-8")?)?;
                Ok(format!("path = {quoted}"))
            }
        }
    }
}
