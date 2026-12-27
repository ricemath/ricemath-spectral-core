//! The shared library names itself: its SONAME is the short name, so a program linked with the full path finds it later.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_spectral_core_capi.so";

/// Finds the built shared library in the target folder of this test run.
fn shared_library() -> PathBuf {
    // The test binary sits in target/<profile>/deps/, the library in target/<profile>/.
    let exe = std::env::current_exe().expect("test binary path");
    let profile_dir = exe
        .parent()
        .and_then(Path::parent)
        .expect("target profile folder");
    let lib = profile_dir.join(SHORT_NAME);
    assert!(lib.is_file(), "shared library not built: {}", lib.display());
    lib
}

/// Runs `readelf -d` on a file and returns its output.
fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf -d failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Returns the NEEDED entries of a readelf dynamic section.
fn needed_entries(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line[start..].find(']')? + start;
            Some(line[start..end].to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    // Given a Linux build, when the library is read, then its SONAME is lib<name>.so.
    let lib = shared_library();
    let dynamic = readelf_dynamic(&lib);
    let soname = dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.split('[').nth(1))
        .and_then(|rest| rest.split(']').next())
        .expect("the library has a SONAME");
    assert_eq!(soname, SHORT_NAME);
}

#[test]
fn program_linked_by_full_path_needs_short_name_only() {
    // Given a program linked with the full path of the library, when its NEEDED list is read,
    // then it names only the short name, not the build folder.
    let lib = shared_library();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let source = root.join("tests/smoke.c");
    let include = root.join("include");
    let out_dir = std::env::temp_dir().join(format!("soname-link-{}", std::process::id()));
    std::fs::create_dir_all(&out_dir).expect("temp folder");
    let program = out_dir.join("smoke-linked");

    let status = Command::new("cc")
        .arg("-std=c99")
        .arg("-I")
        .arg(&include)
        .arg(&source)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()
        .expect("cc runs");
    assert!(status.success(), "linking with the full path failed");

    let needed = needed_entries(&readelf_dynamic(&program));
    let _ = std::fs::remove_dir_all(&out_dir);
    assert!(
        needed.iter().any(|n| n == SHORT_NAME),
        "NEEDED has no {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED names a path: {needed:?}"
    );
}
