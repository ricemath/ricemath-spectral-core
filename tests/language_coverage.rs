//! Proof of the language coverage check (`tools/check_language_functions.py`).
//! Each test runs the tool with the system `python3`; the tool uses the standard library only.
#![cfg(test)]

use std::process::{Command, Output};

#[cfg(test)]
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
    assert!(
        out.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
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

#[test]
fn lists_and_generated_files_pass_the_generator_check() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for module in [
        "axes",
        "cosine",
        "dft",
        "fourier",
        "mixed",
        "realn",
        "trig",
        "uncertainty",
    ] {
        let text = std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv")))
            .expect("module has a list");
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: {line}");
            }
        }
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("number form check runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn documentation_coverage_excludes_only_generated_names() {
    let output = Command::new("python3")
        .args(["-I", "-c", "import sys; sys.path.insert(0, 'tools'); from check_ada_coverage import rust_names; text = 'pub use module::{plain, plain_ratio, manual_ratio, manual_f32};'; assert rust_names(text, {'plain_ratio'}) == {'plain', 'manual_ratio', 'manual_f32'}; assert rust_names(text) == {'plain', 'plain_ratio', 'manual_ratio', 'manual_f32'}"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output().expect("coverage check runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
