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
fn matrix_has_windows_arm_and_the_x86_64_levels() {
    let wf = read(".github/workflows/c-release.yml");
    let (build, _) = wf.split_once("\n  release:").expect("release job");
    let entries: Vec<&str> = build.split("          - target: ").skip(1).collect();
    assert_eq!(entries.len(), 10, "ten archives");
    let arm = entries
        .iter()
        .find(|e| e.starts_with("aarch64-pc-windows-msvc"))
        .expect("Windows on ARM");
    assert!(
        arm.contains("os: windows-11-arm")
            && arm.contains("shared: dll")
            && arm.contains("static: lib")
    );
    assert!(arm.contains("level: baseline"));
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let entry = entries
                .iter()
                .find(|e| e.starts_with(target) && e.contains(&format!("level: {level}\n")))
                .unwrap_or_else(|| panic!("missing {target} {level}"));
            assert!(entry.contains(&format!(
                "rustflags: -C target-cpu={level} -C target-feature=-fma"
            )));
        }
    }
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.contains("level: baseline"))
            .count(),
        6
    );
    assert!(!wf.contains("target-cpu=native"));
    assert!(wf.contains("-arch=$vsarch") && wf.contains("'arm64'"));
    // Baseline names keep the plain target; only levels add a suffix.
    assert!(
        wf.contains("if [[ \"$LEVEL\" != baseline ]]; then package=\"${package}-${LEVEL}\"; fi")
    );
    assert!(wf.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(wf.contains("cmp \"$RUNNER_TEMP/replay/baseline.txt\""));
}

#[test]
fn c_api_page_has_the_level_table() {
    let page = read("docs/c-api.md");
    assert!(page.contains("Recommended"));
    assert!(page.contains("-x86-64-v3") && page.contains("-x86-64-v4"));
    assert!(page.contains("/proc/cpuinfo"));
}
