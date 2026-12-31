//! `tools/bibliography.py --check` fails, with the name, for each broken rule of the register.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "/// Alpha.\npub fn alpha() {}\n";
const WORKS: &str = "[paper1990]\nkind = \"paper\"\nauthors = [\"Doe, J.\"]\ntitle = \"A title\"\nyear = 1990\nchecked = \"no\"\n";
const METHOD: &str = "# Methods\n\n## alpha\n\nText.\n";

/// Builds a small repository in a temporary folder and returns its path.
#[cfg(test)]
fn sample(case: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bib-{case}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let base = [
        ("src/a.rs", SRC),
        ("docs/bibliography/works.toml", WORKS),
        ("docs/bibliography/functions.toml", ""),
        ("docs/bibliography/first-gaps.txt", ""),
        ("docs/missing-citations.txt", ""),
        ("docs/methods/a.md", METHOD),
        ("README.md", "# Sample\n"),
    ];
    for (path, text) in base.iter().chain(files.iter()) {
        let full = root.join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap();
    }
    root
}

/// Returns true, after one line, when the folder `tools/` is absent (an unpacked crate has none).
#[cfg(test)]
fn tools_absent() -> bool {
    let absent = !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir();
    if absent {
        println!("tools/ is absent in this unpacked crate; the bibliography tests are skipped");
    }
    absent
}

#[cfg(test)]
fn tool(root: &Path, mode: &str) -> (bool, String) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    assert!(
        script.is_file(),
        "tools/ is present but tools/bibliography.py is missing"
    );
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(mode)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Runs `--write` and then `--check`, as the gate does after a change.
#[cfg(test)]
fn check_after_write(root: &Path) -> (bool, String) {
    assert!(tool(root, "--write").0);
    tool(root, "--check")
}

#[cfg(test)]
fn fails_with(case: &str, files: &[(&str, &str)], needle: &str) {
    let root = sample(case, files);
    let (ok, text) = check_after_write(&root);
    assert!(!ok, "{case}: the check passed");
    assert!(text.contains(needle), "{case}: {text}");
}

const DEFINITION: &str =
    "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#alpha\"\n";

#[test]
fn a_function_with_no_entry_fails_and_is_named() {
    if tools_absent() {
        return;
    }
    fails_with("noentry", &[], "alpha: public function has no entry");
}

#[test]
fn a_complete_function_passes() {
    if tools_absent() {
        return;
    }
    let root = sample("ok", &[("docs/bibliography/functions.toml", DEFINITION)]);
    let (ok, text) = check_after_write(&root);
    assert!(ok, "{text}");
}

#[test]
fn a_gap_name_that_is_not_in_first_gaps_fails() {
    if tools_absent() {
        return;
    }
    fails_with(
        "newgap",
        &[("docs/missing-citations.txt", "alpha\tno source\n")],
        "alpha: gap name is not in docs/bibliography/first-gaps.txt",
    );
}

#[test]
fn a_listed_gap_passes() {
    if tools_absent() {
        return;
    }
    let root = sample(
        "gapok",
        &[
            ("docs/missing-citations.txt", "alpha\tno source\n"),
            ("docs/bibliography/first-gaps.txt", "alpha\tno source\n"),
        ],
    );
    let (ok, text) = check_after_write(&root);
    assert!(ok, "{text}");
}

#[test]
fn a_function_with_a_read_none_ref_must_be_in_the_gap_list() {
    if tools_absent() {
        return;
    }
    let entry = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#alpha\"\nrefs = [{ work = \"paper1990\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
    fails_with(
        "readnone",
        &[("docs/bibliography/functions.toml", entry)],
        "alpha: function is not complete",
    );
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    if tools_absent() {
        return;
    }
    fails_with(
        "completegap",
        &[
            ("docs/bibliography/functions.toml", DEFINITION),
            ("docs/missing-citations.txt", "alpha\tx\n"),
            ("docs/bibliography/first-gaps.txt", "alpha\tx\n"),
        ],
        "alpha: function is complete",
    );
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    if tools_absent() {
        return;
    }
    let both = format!(
        "{DEFINITION}\n[\"beta\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#alpha\"\n"
    );
    fails_with(
        "nosuch",
        &[("docs/bibliography/functions.toml", &both)],
        "beta: no such public function",
    );
}

#[test]
fn a_ref_that_names_no_work_fails() {
    if tools_absent() {
        return;
    }
    let entry = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#alpha\"\nrefs = [{ work = \"ghost1\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }]\n";
    fails_with(
        "nowork",
        &[("docs/bibliography/functions.toml", entry)],
        "ref names work 'ghost1'",
    );
}

#[test]
fn a_via_ref_without_via_fails() {
    if tools_absent() {
        return;
    }
    let entry = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#alpha\"\nrefs = [{ work = \"paper1990\", locator = \"p. 1\", read = \"via\", role = \"formula\" }]\n";
    fails_with(
        "novia",
        &[("docs/bibliography/functions.toml", entry)],
        "write `via`",
    );
}

#[test]
fn a_missing_heading_fails() {
    if tools_absent() {
        return;
    }
    fails_with(
        "noheading",
        &[
            ("docs/bibliography/functions.toml", DEFINITION),
            ("docs/methods/a.md", "# Methods\n"),
        ],
        "alpha: method heading missing",
    );
}

#[test]
fn a_direct_ref_without_a_locator_fails() {
    if tools_absent() {
        return;
    }
    let entry = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#alpha\"\nrefs = [{ work = \"paper1990\", locator = \"missing\", read = \"direct\", role = \"formula\" }]\n";
    fails_with(
        "nolocator",
        &[("docs/bibliography/functions.toml", entry)],
        "has no locator",
    );
}

#[test]
fn a_generated_file_that_was_edited_fails() {
    if tools_absent() {
        return;
    }
    let root = sample(
        "edited",
        &[("docs/bibliography/functions.toml", DEFINITION)],
    );
    assert!(check_after_write(&root).0);
    fs::write(
        root.join("src/a.rs"),
        "/// Alpha.\n/// edited\npub fn alpha() {}\n",
    )
    .unwrap();
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(
        text.contains("src/a.rs: differs from the generated text"),
        "{text}"
    );
}

#[test]
fn the_made_files_are_written_and_not_compared() {
    if tools_absent() {
        return;
    }
    let root = sample("made", &[("docs/bibliography/functions.toml", DEFINITION)]);
    assert!(check_after_write(&root).0);
    fs::write(root.join("docs/bibliography/works.bib"), "edited\n").unwrap();
    assert!(tool(&root, "--check").0);
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert!(bib.contains("paper1990"), "{bib}");
}

#[test]
fn a_spec_citation_may_not_say_more_than_the_register() {
    if tools_absent() {
        return;
    }
    let spec = "citations:\n  - source: \"x\"\n    work: \"paper1990\"\n    locator: \"p. 1\"\n    read: \"direct\"\n";
    fails_with(
        "spec",
        &[
            ("docs/bibliography/functions.toml", DEFINITION),
            ("spec/alpha.yaml", spec),
        ],
        "more than the register",
    );
}
