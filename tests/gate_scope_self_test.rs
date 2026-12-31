//! Runs the self-test of `tools/gate_scope.py`, the program that leaves out the gate steps of the
//! languages that a review does not touch. The crate package has no tools/ folder, so the test
//! passes with a message when python3 or the program is not there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let program = root.join("tools/gate_scope.py");
    if !program.is_file() {
        println!("tools/gate_scope.py is not in this package: no check");
        return;
    }
    let Ok(output) = Command::new("python3")
        .arg("-I")
        .arg(&program)
        .arg("--self-test")
        .current_dir(root)
        .output()
    else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        println!("python3 is not installed: no check outside the repository gate");
        return;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "gate_scope self-test failed:\n{text}"
    );
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output: {text}"
    );
}
