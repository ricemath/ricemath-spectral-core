//! The shared library names itself: its SONAME is the short name, so a program linked with the full path finds it later.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_spectral_core_capi.so";

/// Collects every file named `SHORT_NAME` below a folder.
#[cfg(test)]
fn find_named(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        // The file type of an entry does not follow a symbolic link: a link to a parent folder
        // (a wine drive, for example) would otherwise make the walk endless.
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            find_named(&path, found);
        } else if path.file_name().is_some_and(|n| n == SHORT_NAME) {
            found.push(path);
        }
    }
}

/// Finds the most recent built shared library in the target folder.
#[cfg(test)]
fn shared_library() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target = root.join("../target");
    let mut found = Vec::new();
    find_named(&target, &mut found);
    found
        .into_iter()
        .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
        .unwrap()
}

/// Runs `readelf -d` on a file and returns its output.
#[cfg(test)]
fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        path.display()
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Returns the NEEDED entries of a readelf dynamic section.
#[cfg(test)]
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
        .unwrap();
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
    std::fs::create_dir_all(&out_dir).unwrap();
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
        .unwrap();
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
