//! The C archive workflow: pinned actions, current runners, library names, tag-only publish.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
}

#[test]
fn each_action_has_a_full_commit_id() {
    let wf = read(".github/workflows/c-release.yml");
    let mut count = 0;
    for line in wf.lines() {
        let line = line.trim();
        let Some(rest) = line
            .strip_prefix("- uses:")
            .or_else(|| line.strip_prefix("uses:"))
        else {
            continue;
        };
        let rest = rest.trim();
        assert!(!rest.starts_with("ricemath/"), "no ricemath action: {rest}");
        let id = rest.split('@').nth(1).expect("action has a ref");
        let id = id.split_whitespace().next().expect("ref");
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "not a commit id: {rest}"
        );
        count += 1;
    }
    assert!(count >= 4);
}

#[test]
fn no_retired_runner() {
    let wf = read(".github/workflows/c-release.yml");
    assert!(!wf.contains("macos-13") && !wf.contains("macos-14"));
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
    ] {
        assert!(
            wf.contains(&format!("target: {target}")),
            "missing {target}"
        );
    }
}

#[test]
fn names_are_those_of_cargo_toml() {
    let wf = read(".github/workflows/c-release.yml");
    let root = read("Cargo.toml");
    let capi = read("capi/Cargo.toml");
    assert!(root.contains("name = \"ricemath-spectral-core\""));
    assert!(capi.contains("name = \"ricemath-spectral-core-capi\""));
    assert!(capi.contains("name = \"ricemath_spectral_core_capi\""));
    assert!(wf.contains("LIB_CAPI_PACKAGE: ricemath-spectral-core-capi"));
    assert!(wf.contains("LIB_CAPI_FILE: ricemath_spectral_core_capi"));
    assert!(wf.contains("LIB_HEADER: ricemath_spectral_core.h"));
    assert!(!wf.contains("roots"));
}

#[test]
fn only_a_tag_publishes() {
    let wf = read(".github/workflows/c-release.yml");
    assert!(wf.contains("tags: ['v*', 'c-v*']"));
    assert!(wf.contains("workflow_dispatch:"));
    let (build, release) = wf.split_once("\n  release:").expect("release job");
    assert!(release.contains("github.event_name == 'push'"));
    assert!(release.contains("refs/tags/v") && release.contains("refs/tags/c-v"));
    assert!(!build.contains("gh release") && !build.contains("contents: write"));
}

#[test]
fn c_api_page_has_download_steps_and_platforms() {
    let page = read("docs/c-api.md");
    assert!(page.contains("## Download an archive"));
    assert!(page.contains("SHA256SUMS.txt"));
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-pc-windows-msvc",
        "aarch64-apple-darwin",
    ] {
        assert!(page.contains(target), "missing {target}");
    }
}

#[test]
fn maven_workflow_pins_actions_and_publishes_only_on_a_version_tag() {
    let wf = read(".github/workflows/maven.yml");
    let mut count = 0;
    for line in wf.lines() {
        let line = line.trim();
        let Some(rest) = line
            .strip_prefix("- uses:")
            .or_else(|| line.strip_prefix("uses:"))
        else {
            continue;
        };
        let rest = rest.trim();
        assert!(!rest.starts_with("ricemath/"), "no ricemath action: {rest}");
        let id = rest.split('@').nth(1).expect("action has a ref");
        let id = id.split_whitespace().next().expect("ref");
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "not a commit id: {rest}"
        );
        count += 1;
    }
    assert!(count >= 4);
    assert!(wf.contains("tags: ['v*']"));
    assert!(wf.contains("environment: maven-central"));
    assert_eq!(
        wf.matches("startsWith(github.ref, 'refs/tags/v')").count(),
        1
    );
    assert!(wf.contains("is not set"));
    assert!(wf.contains("already on Maven Central"));
}
