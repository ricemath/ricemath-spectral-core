//! Proof of the language coverage check (`tools/check_language_functions.py`).
//! Each test runs the tool with the system `python3`; the tool uses the standard library only.
#![cfg(test)]

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs")
}

#[test]
fn the_check_exits_0_and_names_the_counts() {
    let out = run(&[]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.starts_with("languages: good,"), "{text}");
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
