//! The Maven workflow: pinned actions, tag-only publish.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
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
