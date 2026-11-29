//! Shared asset preflight: checks presence, not protocol validity.
use std::{io, path::Path};
pub const REQUIRED: &[&str] = &[
    "assets/favicon.b64",
    "assets/world.frames",
    "assets/config.frames",
    "assets/known.bin",
    "assets/features.bin",
    "assets/join.bin",
    "assets/poster.pkt",
];
pub fn check(root: &Path) -> io::Result<()> {
    let missing: Vec<_> = REQUIRED
        .iter()
        .filter(|name| {
            !root
                .join(name)
                .metadata()
                .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
        })
        .copied()
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(io::Error::new(io::ErrorKind::NotFound, format!(
        "Missing or empty assets: {}. Restore the original assets directory; Repomix omits binary files.",
        missing.join(", ")
    )))
}
