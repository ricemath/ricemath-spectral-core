//! A tool that is not installed stops the gate: `require_tools` of `tools/gate_tools.sh` fails
//! and names each missing tool.

use std::path::Path;
use std::process::Command;

#[test]
fn require_tools_names_every_missing_tool_and_fails() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = root.join("tools/gate_tools.sh");
    if !lib.is_file() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "tools/gate_tools.sh is missing"
        );
        println!("tools/gate_tools.sh is not in this package: no check");
        return;
    }
    let empty = std::env::temp_dir().join("gate_missing_tool_empty_path");
    std::fs::create_dir_all(&empty).expect("temp folder is made");
    let script = format!(
        ". '{}'; require_tools no_such_tool_a no_such_tool_b",
        lib.display()
    );
    let output = Command::new("/bin/bash")
        .arg("-c")
        .arg(&script)
        .env("PATH", &empty)
        .output()
        .expect("bash runs");
    let err = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "exit code 1: {err}");
    assert!(err.contains("MISSING TOOL: no_such_tool_a"), "{err}");
    assert!(err.contains("MISSING TOOL: no_such_tool_b"), "{err}");
}

#[test]
fn require_tools_passes_when_all_tools_are_there() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = root.join("tools/gate_tools.sh");
    if !lib.is_file() {
        return;
    }
    let script = format!(". '{}'; require_tools bash", lib.display());
    let status = Command::new("/bin/bash")
        .arg("-c")
        .arg(&script)
        .status()
        .expect("bash runs");
    assert!(status.success());
}
