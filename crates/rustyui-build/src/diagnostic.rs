//! Represent source locations consistently across the HTML and CSS front ends.
use std::{
    fmt,
    path::{Path, PathBuf},
};

/// A compiler error with a one-based Unicode scalar line and column.
#[derive(Clone)]
pub struct Diagnostic {
    path: PathBuf,
    line: usize,
    column: usize,
    message: String,
}

impl Diagnostic {
    /// Position in the input document, counted from one.
    pub fn position(&self) -> (usize, usize) {
        (self.line, self.column)
    }
    /// Path that a developer can open at the reported position.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// The source error without its editor location.
    pub fn message(&self) -> &str {
        &self.message
    }
    /// Attach a message to an already resolved source position.
    pub(crate) fn new(path: &Path, line: usize, column: usize, message: impl Into<String>) -> Self {
        Self {
            path: path.to_owned(),
            line,
            column,
            message: message.into(),
        }
    }

    /// Locate a token starting at a UTF-8 character boundary.
    pub(crate) fn at(path: &Path, source: &str, byte: usize, message: impl Into<String>) -> Self {
        let prefix = &source[..byte];
        Self::new(
            path,
            prefix.bytes().filter(|&c| c == b'\n').count() + 1,
            prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1,
            message,
        )
    }
}

impl fmt::Display for Diagnostic {
    /// Print an editor-friendly file, line, column and explanation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: {}",
            self.path.display(),
            self.line,
            self.column,
            self.message
        )
    }
}

impl fmt::Debug for Diagnostic {
    /// Cargo prints returned build-script errors with Debug. Keep their editor-friendly form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for Diagnostic {}
