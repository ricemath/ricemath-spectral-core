//! The shared list must have a C binding or a documented reason.

use std::process::Command;

#[test]
fn shared_forms_have_exports_or_a_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let result = Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let header = include_str!("../include/ricemath_spectral_core.h");
    for name in ["rfft", "rfftn"] {
        for suffix in ["f32", "ratio", "i64"] {
            assert!(header.contains(&format!("rm_spectralcore_{name}_{suffix}(")));
        }
    }
}
