//! The first-release files: workflows pinned and tag-only, no stored registry secret, Go licences,
//! and the release order page.

use std::fs;
use std::process::Command;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
}

/// The text of a joined file, made at run time by the parts tool.
fn joined(name: &str) -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).expect("utf-8 text")
}

const FILES: [(&str, &str); 3] = [
    (".github/workflows/release.yml", "v*"),
    (".github/workflows/npm.yml", "npm-v*"),
    (".github/workflows/cpan.yml", "perl-v*"),
];

#[test]
fn workflows_pin_actions_hold_no_registry_secret_and_publish_for_their_own_tag() {
    for (path, tag) in FILES {
        let wf = read(path);
        assert!(wf.contains("workflow_dispatch:"), "{path}: manual start");
        assert!(
            wf.contains(&format!("tags: [\"{tag}\"]")) || wf.contains(&format!("tags: ['{tag}']")),
            "{path}: tag {tag}"
        );
        assert!(!wf.contains("secrets."), "{path}: stored secret");
        for line in wf.lines().filter_map(|l| {
            l.trim()
                .strip_prefix("- uses: ")
                .or_else(|| l.trim().strip_prefix("uses: "))
        }) {
            let (_, rest) = line.split_once('@').expect("action has a ref");
            let id: String = rest.chars().take_while(char::is_ascii_hexdigit).collect();
            assert_eq!(id.len(), 40, "{path}: action not pinned: {line}");
        }
    }
    assert!(read(".github/workflows/npm.yml").contains("startsWith(github.ref_name, 'npm-v')"));
    assert!(read(".github/workflows/cpan.yml").contains("refs/tags/perl-v"));
    assert!(read(".github/workflows/release.yml").contains("refs/tags/v"));
}

#[test]
fn wheels_workflow_publishes_only_on_py_tags_and_the_version_is_0_1_0() {
    let wf = read(".github/workflows/wheels.yml");
    assert!(wf.contains("tags: ['py-v*']"));
    assert!(!wf.contains("'v*'"));
    assert!(wf.contains("startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(wf.contains("environment: pypi"));
    assert!(wf.contains("id-token: write"));
    let cargo = read("Cargo.toml");
    assert!(cargo.contains("version = \"0.1.0\""));
    assert!(!cargo.contains("publish = false"));
    assert!(joined("CHANGELOG.md").contains("## 0.1.0 - 2026-12-24"));
}

#[test]
fn go_has_the_licence_files_and_the_module_path() {
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert_eq!(read(&format!("go/{name}")), read(name), "go/{name}");
    }
    assert!(read("go/go.mod").starts_with("module ricemath.com/spectral-core\n"));
    assert!(fs::metadata("go/CHANGELOG.md").is_ok() && fs::metadata("go/INSTALL.md").is_ok());
}

#[test]
fn release_page_names_each_registry_its_tag_and_its_check() {
    let page = read("docs/release-first.md");
    for word in [
        "crates.io",
        "npm",
        "CPAN",
        "pkg.go.dev",
        "`v0.1.0`",
        "`npm-v0.1.0`",
        "`perl-v0.1.0`",
        "Check",
    ] {
        assert!(page.contains(word), "docs/release-first.md lacks {word}");
    }
}
