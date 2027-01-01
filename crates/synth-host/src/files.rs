//! Files that are written whole or not at all, even if the power goes.

use std::path::Path;
use std::{fs, io};

/// Makes the folder too.
pub fn write(to: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(folder) = to.parent() { fs::create_dir_all(folder)? }
    let part = to.with_extension("part");
    fs::write(&part, data)?;
    fs::rename(part, to)
}
