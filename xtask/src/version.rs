//! Stable MAJOR.MINOR.PATCH versions; prerelease/build labels are not supported.
use crate::{run, Result};
use std::{fmt, fs};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64, pub u64, pub u64);
impl Version {
    pub fn parse(value: &str) -> Result<Self> {
        let parts: Vec<_> = value.split('.').collect();
        if parts.len() != 3
            || parts.iter().any(|part| {
                part.is_empty()
                    || !part.bytes().all(|c| c.is_ascii_digit())
                    || (part.len() > 1 && part.starts_with('0'))
            })
        {
            return Err("Use a stable version X.Y.Z, without leading zeros or suffixes".into());
        }
        Ok(Self(
            parts[0].parse()?,
            parts[1].parse()?,
            parts[2].parse()?,
        ))
    }
    pub fn next(self, increment: &str) -> Result<Self> {
        let add = |n: u64| n.checked_add(1).ok_or("Version overflow");
        let next = match increment {
            "major" => Self(add(self.0)?, 0, 0),
            "minor" => Self(self.0, add(self.1)?, 0),
            "patch" => Self(self.0, self.1, add(self.2)?),
            other => Self::parse(other)?,
        };
        if next <= self {
            return Err("New version must be greater than current version".into());
        }
        Ok(next)
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}
fn version_line(manifest: &str) -> Result<(usize, Version)> {
    let mut package = false;
    let mut found = None;
    for (index, line) in manifest.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            package = trimmed == "[package]";
        }
        if !package {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            if key.trim() == "version" {
                if found.is_some() {
                    return Err("Duplicate package version".into());
                }
                let value = value
                    .trim()
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .ok_or("Expected a quoted stable package version on its own line")?;
                found = Some((index, Version::parse(value)?));
            }
        }
    }
    found.ok_or_else(|| "No explicit [package] version found".into())
}
pub fn current() -> Result<Version> {
    Ok(version_line(&fs::read_to_string("Cargo.toml")?)?.1)
}
pub fn bump(increment: &str, apply: bool) -> Result<()> {
    let original = fs::read_to_string("Cargo.toml")?;
    let (index, current) = version_line(&original)?;
    let next = current.next(increment)?;
    println!(
        "{current} -> {next}{}",
        if apply {
            ""
        } else {
            " (preview; use --apply to write Cargo.toml and Cargo.lock)"
        }
    );
    if !apply {
        return Ok(());
    }
    let lock = match fs::read("Cargo.lock") {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    let mut lines: Vec<_> = original.lines().map(str::to_owned).collect();
    lines[index] = format!("version = \"{next}\"");
    fs::write("Cargo.toml", format!("{}\n", lines.join("\n")))?;
    if let Err(error) = run("cargo", &["generate-lockfile", "--offline"]) {
        fs::write("Cargo.toml", original)?;
        match lock {
            Some(bytes) => fs::write("Cargo.lock", bytes)?,
            None if std::path::Path::new("Cargo.lock").exists() => fs::remove_file("Cargo.lock")?,
            None => (),
        }
        return Err(error);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn increments_reset_lower_components() {
        let v = Version(1, 9, 3);
        assert_eq!(v.next("major").unwrap(), Version(2, 0, 0));
        assert_eq!(v.next("minor").unwrap(), Version(1, 10, 0));
        assert_eq!(v.next("patch").unwrap(), Version(1, 9, 4));
        assert_eq!(v.next("2.3.4").unwrap(), Version(2, 3, 4));
    }
    #[test]
    fn invalid_and_non_increasing_versions_are_rejected() {
        for value in [
            "01.2.3",
            "1.2",
            "v1.2.3",
            "1.2.3-beta",
            "1.2.3+build",
            "1.-2.3",
            "1.2.3\n",
        ] {
            assert!(Version::parse(value).is_err(), "{value}");
        }
        assert!(Version(1, 2, 3).next("1.2.3").is_err());
        assert!(Version(1, 2, 3).next("0.9.0").is_err());
        assert!(Version(1, 2, u64::MAX).next("patch").is_err());
    }
    #[test]
    fn only_root_package_version_is_selected() {
        let manifest = "[package]\nname = \"myosotis\"\nversion = \"1.2.3\"\n[dependencies]\nversion = \"9.9.9\"\n";
        assert_eq!(version_line(manifest).unwrap(), (2, Version(1, 2, 3)));
        assert!(version_line("[workspace.package]\nversion = \"1.2.3\"").is_err());
    }
}
