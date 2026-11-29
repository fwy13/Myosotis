//! Repository tasks, independent of the server and third-party crates.
#[path = "../../support/assets.rs"]
mod assets;
mod commit;
mod release;
mod version;
use std::{
    env,
    error::Error,
    path::Path,
    process::{Command, ExitCode},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn run(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program).args(args).status()?;
    if !status.success() {
        return Err(format!("{program} {} failed ({status})", args.join(" ")).into());
    }
    Ok(())
}
fn output(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program).args(args).output()?;
    if !output.status.success() {
        return Err(format!("{program}: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
fn check() -> Result<()> {
    assets::check(Path::new("."))?;
    run("cargo", &["fmt", "--all", "--", "--check"])?;
    run("cargo", &["test", "--workspace", "--locked"])?;
    run(
        "cargo",
        &[
            "test",
            "--package",
            "myosotis",
            "--locked",
            "--no-default-features",
        ],
    )?;
    Ok(())
}
fn main() -> ExitCode {
    match dispatch() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("xtask: {error}");
            ExitCode::FAILURE
        }
    }
}
fn dispatch() -> Result<()> {
    env::set_current_dir(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .ok_or("missing workspace")?,
    )?;
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["help"] | ["--help"] => println!(
            "cargo xtask assets\ncargo xtask test-core\ncargo xtask check\ncargo xtask bump <patch|minor|major|X.Y.Z> [--apply]\ncargo xtask package <host|armv7-unknown-linux-musleabihf|aarch64-unknown-linux-musl> <prebaked|runtime>\ncargo xtask tag\n\nBump previews by default. Package checks, builds, archives and writes checksums.\nTag creates a local annotated tag on a clean, checked commit. Nothing pushes automatically."
        ),
        ["assets"] => { assets::check(Path::new("."))?; println!("Required assets are present and nonempty."); }
        ["check"] => check()?,
        ["test-core"] => {
            std::fs::create_dir_all("target")?;
            run("rustc", &["--edition=2021", "--test", "support/core_tests.rs", "-o", "target/core-tests"])?;
            run("./target/core-tests", &[])?;
        }
        ["bump", increment] => version::bump(increment, false)?,
        ["bump", increment, "--apply"] => version::bump(increment, true)?,
        ["commit"] => commit::commit()?,
        ["package", target, mode] => release::package(target, mode)?,
        ["tag"] => release::tag()?,
        _ => return Err("Invalid arguments. Run cargo xtask help".into()),
    }
    Ok(())
}
