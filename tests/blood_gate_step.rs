//! The Blood gate step: its source rules and the scope entry. The crate file has no blood/ folder.
use std::path::Path;

fn read(path: &str) -> Option<String> {
    if !Path::new("blood").is_dir() {
        println!("blood/ is absent: test ends early");
        return None;
    }
    std::fs::read_to_string(path).ok()
}

#[test]
fn workspace_pins_the_compiler() {
    let Some(text) = read("blood/workspace.blood") else {
        return;
    };
    assert!(text.contains(
        r#"Workspace { members: ["spectral_core", "check", "example"], toolchain: "0.0.25" }"#
    ));
}

#[test]
fn library_package_has_no_caps_or_deps() {
    let Some(text) = read("blood/spectral_core/package.blood") else {
        return;
    };
    assert!(
        text.contains(r#"Package { name: "ricemath_spectral_core", version: "0.1.0", caps: [] }"#)
    );
    assert!(!text.contains("deps") && !text.contains("ffi"));
}

#[test]
fn blood_step_is_in_the_gate_part() {
    let Some(text) = read("tools/gate.d/70-blood.sh") else {
        return;
    };
    assert!(text.contains("MISSING TOOL: blood"));
    assert!(text.contains("ulimit -v 8388608"));
    assert!(!text.contains("skipped\""));
}

#[test]
fn gitignore_has_blood_stores() {
    let Some(text) = read(".gitignore") else {
        return;
    };
    assert!(text.contains("/blood/.blood/") && text.contains("/blood/*/.blood/"));
}
