//! The platform workflow finds the one `.crate` file with the star still expanded in Alpine,
//! and registers the QEMU emulators before the cross tests run.
//! This file reads the repository and runs `sh`, so `Cargo.toml` leaves it out of the package.
#![cfg(test)]

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn workflow() -> String {
    fs::read_to_string(format!(
        "{}/.github/workflows/platform-tests.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("workflow is readable")
}

// Lines of the Alpine script that find the .crate file: from the glob line to the check of the file.
fn find_package_snippet(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|l| {
            l.trim_start()
                .starts_with("set -- \"${CARGO_TARGET_DIR:-target}\"/package/")
        })
        .expect("Alpine script finds the package with a glob");
    let end = lines
        .iter()
        .position(|l| l.contains("if [ ! -f \"$1\" ]"))
        .expect("Alpine script checks the file");
    assert!(end > start, "check comes after the glob");
    let snippet: Vec<&str> = lines[start..=end].iter().map(|l| l.trim()).collect();
    snippet.join("\n")
}

fn temp_case_dir(files: usize) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "platform-alpine-{}-{n}-{files}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("target/package")).expect("temp folder");
    for i in 0..files {
        fs::write(dir.join(format!("target/package/demo-0.{i}.0.crate")), b"x")
            .expect("write crate");
    }
    dir
}

fn run_find(files: usize) -> i32 {
    let text = workflow();
    let snippet = find_package_snippet(&text);
    // The workflow turns globs on before this line; the script below does the same.
    let script = format!("set +f\n{snippet}\nexit 0\n");
    let dir = temp_case_dir(files);
    let status = Command::new("sh")
        .arg("-c")
        .arg(&script)
        .current_dir(&dir)
        .env("CRATE_NAME", "demo")
        .env_remove("CARGO_TARGET_DIR")
        .status()
        .expect("sh runs");
    let _ = fs::remove_dir_all(&dir);
    status.code().expect("exit code")
}

#[test]
fn alpine_finds_exactly_one_crate_file_with_the_star_expanded() {
    assert_eq!(run_find(1), 0, "one .crate file passes");
    assert_eq!(run_find(0), 1, "no .crate file fails");
    assert_eq!(run_find(2), 1, "two .crate files fail");
}

#[test]
fn alpine_splits_extra_args_without_globs_and_turns_globs_back_on() {
    let text = workflow();
    let musl_start = text.find("\n  musl:\n").expect("musl job");
    let musl_end = text.find("\n  emulated:\n").expect("emulated job");
    let musl = &text[musl_start..musl_end];
    let set_f = musl.find("set -f").expect("set -f around EXTRA_ARGS");
    let split = musl.find("set -- $EXTRA_ARGS").expect("EXTRA_ARGS split");
    assert!(set_f < split, "set -f comes before the split");
    let find = musl
        .find("package/\"$CRATE_NAME\"-*.crate")
        .expect("find line");
    let before_find = &musl[..find];
    assert!(
        before_find.rfind("set +f").expect("set +f") > before_find.rfind("set -f").expect("set -f"),
        "globs are on before the find line"
    );
    assert!(musl.contains("expected exactly one .crate file, found $#"));
}

#[test]
fn emulated_job_registers_binfmt_before_the_cross_tests() {
    let text = workflow();
    let start = text.find("\n  emulated:\n").expect("emulated job");
    let job = &text[start..];
    let install = job
        .find("tonistiigi/binfmt --install all")
        .expect("binfmt install step");
    let cross_at = job.find("cross test --release").expect("cross test step");
    assert!(
        install < cross_at,
        "emulator step comes before the test step"
    );
}

#[test]
fn big_endian_and_powerpc_check_binfmt_version_eight_or_later() {
    let text = workflow();
    let start = text.find("\n  emulated:\n").expect("emulated job");
    let job = &text[start..];
    let check = job
        .find("docker run --rm --privileged tonistiigi/binfmt --version")
        .expect("version step");
    let cross_at = job.find("cross test --release").expect("cross test step");
    assert!(check < cross_at, "version check comes before the test step");
    assert!(
        job.contains(
            "s390x-unknown-linux-gnu' || matrix.target == 'powerpc64le-unknown-linux-gnu'"
        )
    );
    assert!(job.contains("-lt 8"));
}
