//! Proof of the language coverage check (`tools/check_language_functions.py`).
//! Each test runs the tool with the system `python3`; the tool uses the standard library only.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs")
}

fn coverage_with(extra: &str, name: &str) -> PathBuf {
    let base = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/language-coverage.md"
    ))
    .expect("table");
    let path = std::env::temp_dir().join(format!(
        "language_coverage_{}_{name}.md",
        std::process::id()
    ));
    fs::write(&path, format!("{base}{extra}\n")).expect("write");
    path
}

#[test]
fn the_check_prints_one_line_for_each_language_and_exits_0() {
    let out = run(&[]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    for lang in [
        "go",
        "python",
        "wasm",
        "r",
        "perl",
        "java",
        "csharp",
        "ada",
        "fortran",
        "matlab",
        "excel",
        "excel-xll",
        "cobol",
    ] {
        assert!(
            text.lines()
                .any(|l| l.starts_with(&format!("{lang}: ")) && l.contains("functions found")),
            "{lang}: {text}"
        );
    }
}

#[test]
fn the_self_test_names_a_removed_function() {
    let out = run(&["--self-test"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn a_reason_not_written_yet_fails() {
    let path = coverage_with("| go | `fft` | not written yet |", "reason");
    let out = run(&["--coverage", path.to_str().expect("utf8")]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("bad reason"));
}

#[test]
fn an_exception_for_a_function_that_is_there_fails() {
    let path = coverage_with("| go | `fft` | the Go name is Fourier |", "stale");
    let out = run(&["--coverage", path.to_str().expect("utf8")]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("not necessary"));
}
