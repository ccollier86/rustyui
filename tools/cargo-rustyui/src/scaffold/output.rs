//! Write a new Cargo project transactionally while preserving existing files.
use crate::Result;
use std::{fs, path::Path};

/// Create the requested directories and files, removing only paths created by this invocation after a failure.
pub(super) fn write(dest: &Path, directories: &[&str], inputs: &[(&str, &str)]) -> Result<()> {
    fs::create_dir(dest).map_err(|e| format!("{}: create a new directory: {e}", dest.display()))?;
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    let result = (|| -> std::io::Result<()> {
        for sub in directories {
            let d = dest.join(sub);
            fs::create_dir(&d)?;
            dirs.push(d);
        }
        for &(file, content) in inputs {
            use std::io::Write;
            let path = dest.join(file);
            let mut output = fs::File::create_new(&path)?;
            files.push(path);
            output.write_all(content.as_bytes())?;
        }
        Ok(())
    })();
    if let Err(e) = result {
        for file in files.into_iter().rev() {
            fs::remove_file(file)?;
        }
        for d in dirs.into_iter().rev() {
            fs::remove_dir(d)?;
        }
        fs::remove_dir(dest)?;
        return Err(e.into());
    }
    Ok(())
}
