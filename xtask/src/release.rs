use crate::{check, output, run, version, Result};
use std::{fs, path::Path, process::Command};

pub fn package(target: &str, mode: &str) -> Result<()> {
    if !["prebaked", "runtime"].contains(&mode) {
        return Err("Mode must be prebaked or runtime".into());
    }
    let target = match target {
        "host" => output("rustc", &["-vV"])?.lines()
            .find_map(|line| line.strip_prefix("host: ")).ok_or("Missing rustc host")?.to_owned(),
        "armv7-unknown-linux-musleabihf" | "aarch64-unknown-linux-musl" => target.to_owned(),
        _ => return Err("Unsupported target; use host, armv7-unknown-linux-musleabihf or aarch64-unknown-linux-musl".into()),
    };
    if !target.contains("linux") {
        return Err("Server and packaging currently require Linux".into());
    }
    if std::env::var_os("CARGO_TARGET_DIR").is_some()
        || std::env::var_os("CARGO_BUILD_TARGET_DIR").is_some()
    {
        return Err("Unset CARGO_TARGET_DIR/CARGO_BUILD_TARGET_DIR when packaging".into());
    }
    let name = format!("myosotis-v{}-{target}-{mode}", version::current()?);
    let dist = Path::new("dist");
    let dir = dist.join(&name);
    let archive = dist.join(format!("{name}.tar.gz"));
    let sum = dist.join(format!("{name}.tar.gz.sha256"));
    if dir.exists() || archive.exists() || sum.exists() {
        return Err("Release output already exists; move it aside first".into());
    }
    output("tar", &["--version"])?;
    output("sha256sum", &["--version"])?;
    check()?;
    let mut args = vec![
        "build",
        "--package",
        "myosotis",
        "--release",
        "--locked",
        "--target",
        &target,
    ];
    if mode == "runtime" {
        args.push("--no-default-features");
    }
    run("cargo", &args)?;
    fs::create_dir_all(dist)?;
    fs::create_dir(&dir)?;
    let result = (|| -> Result<()> {
        fs::copy(
            format!("target/{target}/release/myosotis"),
            dir.join("myosotis"),
        )?;
        fs::copy("README.md", dir.join("README.md"))?;
        fs::create_dir(dir.join("docs"))?;
        for entry in fs::read_dir("docs")? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                fs::copy(entry.path(), dir.join("docs").join(entry.file_name()))?;
            }
        }
        fs::write(
            dir.join("BUILD.txt"),
            format!(
                "version={}\ntarget={target}\nmode={mode}\n{}",
                version::current()?,
                output("rustc", &["-V"])?
            ),
        )?;
        let digest = Command::new("sha256sum")
            .current_dir(&dir)
            .arg("myosotis")
            .output()?;
        if !digest.status.success() {
            return Err("Binary checksum failed".into());
        }
        fs::write(dir.join("SHA256SUMS"), digest.stdout)?;
        let status = Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(dist)
            .arg(&name)
            .status()?;
        if !status.success() {
            return Err("Archive creation failed".into());
        }
        let digest = Command::new("sha256sum")
            .current_dir(dist)
            .arg(format!("{name}.tar.gz"))
            .output()?;
        if !digest.status.success() {
            return Err("Archive checksum failed".into());
        }
        fs::write(&sum, digest.stdout)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_file(&archive);
        let _ = fs::remove_file(&sum);
    }
    result?;
    println!("Created {} and {}", archive.display(), sum.display());
    Ok(())
}
pub fn tag() -> Result<()> {
    if !output("git", &["status", "--porcelain"])?.trim().is_empty() {
        return Err("Commit or stash changes before creating a release tag".into());
    }
    for asset in crate::assets::REQUIRED {
        output("git", &["ls-files", "--error-unmatch", asset])?;
    }
    let tag = format!("v{}", version::current()?);
    if !output("git", &["tag", "--list", &tag])?.trim().is_empty() {
        return Err(format!("Tag {tag} already exists").into());
    }
    check()?;
    if !output("git", &["status", "--porcelain"])?.trim().is_empty() {
        return Err("Checks changed the working tree; review before tagging".into());
    }
    run("git", &["tag", "-a", &tag, "-m", &format!("Release {tag}")])?;
    println!("Created local tag {tag}. Publish when ready: git push origin {tag}");
    Ok(())
}
