//! Every `uses:` line of every workflow is a local file or an action pinned to a full commit id.

use std::fs;

/// Returns the target of a `uses:` line, or `None` when the line has none.
fn uses_target(line: &str) -> Option<&str> {
    let line = line.trim();
    let line = line.strip_prefix("- ").unwrap_or(line);
    line.strip_prefix("uses:").map(str::trim)
}

/// Checks one target. Returns the reason when it is not allowed.
fn problem(target: &str) -> Option<String> {
    let target = target.split_whitespace().next().unwrap_or("");
    if target.starts_with("./") {
        return None;
    }
    if target.to_ascii_lowercase().starts_with("ricemath/") {
        return Some(format!("names a ricemath repository: {target}"));
    }
    let id = target.split('@').nth(1).unwrap_or("");
    if id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        None
    } else {
        Some(format!("no 40-character commit id: {target}"))
    }
}

#[test]
fn every_uses_line_is_local_or_pinned_and_none_names_a_ricemath_repository() {
    let dir = format!("{}/.github/workflows", env!("CARGO_MANIFEST_DIR"));
    let mut files = 0;
    let mut uses = 0;
    for entry in fs::read_dir(&dir).expect("workflow folder is readable") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        files += 1;
        let text = fs::read_to_string(&path).expect("workflow is readable");
        for line in text.lines() {
            if let Some(target) = uses_target(line) {
                uses += 1;
                assert_eq!(problem(target), None, "{}: {line}", path.display());
            }
        }
    }
    assert!(files >= 10, "workflow files found: {files}");
    assert!(uses > 20, "uses lines found: {uses}");
}

#[test]
fn checker_rejects_a_ricemath_call_and_an_unpinned_action() {
    assert!(
        problem("ricemath/x/.github/workflows/a.yml@cf8d8115f098bbce09c3b430c688cb653932723a")
            .is_some()
    );
    assert!(problem("actions/checkout@v4").is_some());
    assert!(problem("actions/checkout").is_some());
    assert!(problem("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b").is_some());
    assert!(problem("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7").is_none());
    assert!(problem("./.github/workflows/wheels.yml").is_none());
}

#[test]
fn wheels_workflow_keeps_the_tag_trigger_and_the_pypi_publish_job() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let wf = fs::read_to_string(format!("{dir}/.github/workflows/wheels.yml")).expect("readable");
    assert!(wf.contains("tags: ['py-v*']"));
    assert!(wf.contains("  publish:\n    name: publish\n"));
    assert!(wf.contains("environment: pypi"));
    assert!(wf.contains("id-token: write"));
    assert!(wf.contains("uses: ./.github/workflows/platform-wheels.yml"));
    let ci =
        fs::read_to_string(format!("{dir}/.github/workflows/release-ci.yml")).expect("readable");
    assert!(ci.contains("uses: ./.github/workflows/platform-tests.yml"));
}
