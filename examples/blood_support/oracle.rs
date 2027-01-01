//! Build the private reference without changing the public library.
use std::io::Write as _;
use std::process::{Command, Output, Stdio};

fn checked(command: &mut Command) -> Result<Output, core::fmt::Error> {
    let output = command.output().map_err(|_| core::fmt::Error)?;
    if !output.status.success() {
        std::io::stderr()
            .lock()
            .write_all(&output.stderr)
            .map_err(|_| core::fmt::Error)?;
        return Err(core::fmt::Error);
    }
    Ok(output)
}

pub(super) fn table() -> Result<Vec<u8>, core::fmt::Error> {
    let metadata = checked(Command::new("cargo").args([
        "metadata",
        "--offline",
        "--locked",
        "--format-version",
        "1",
    ]))?;
    let mut prepare = Command::new("python3")
        .args(["-I", "tools/blood_reference.py"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| core::fmt::Error)?;
    prepare
        .stdin
        .take()
        .ok_or(core::fmt::Error)?
        .write_all(&metadata.stdout)
        .map_err(|_| core::fmt::Error)?;
    let prepared = prepare.wait_with_output().map_err(|_| core::fmt::Error)?;
    if !prepared.status.success() {
        std::io::stderr()
            .lock()
            .write_all(&prepared.stderr)
            .map_err(|_| core::fmt::Error)?;
        return Err(core::fmt::Error);
    }
    let manifest = String::from_utf8(prepared.stdout).map_err(|_| core::fmt::Error)?;
    let output = checked(Command::new("cargo").args([
        "run",
        "--offline",
        "--quiet",
        "--manifest-path",
        manifest.trim(),
    ]))?;
    Ok(output.stdout)
}
