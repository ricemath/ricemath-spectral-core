//! The Blood gate step: its source rules and the scope entry. The crate file has no blood/ folder.
use std::path::Path;

#[cfg(test)]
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
        r#"Workspace { members: ["spectral_core", "check", "example", "bench"], toolchain: "0.0.25" }"#
    ));
}

#[test]
fn bench_package_has_only_library_dep_and_no_caps_or_ffi() {
    let Some(text) = read("blood/bench/package.blood") else {
        return;
    };
    let compact: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(
        compact,
        r#"Package { name: "bench" deps: [Dep { name: "ricemath_spectral_core" }] caps: [] }"#
    );
    assert!(!text.contains("ffi") && !text.contains("version"));
}

#[test]
fn bench_suite_has_40_benchmarks_and_performance_page() {
    let Some(perf) = read("blood/PERFORMANCE.md") else {
        return;
    };
    assert!(!perf.contains("<!-- user-page -->"));
    let mut bench_count = 0usize;
    let Ok(entries) = std::fs::read_dir("blood/bench") else {
        panic!("blood/bench directory missing");
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("blood")
            || path.file_name().and_then(|s| s.to_str()) == Some("package.blood")
        {
            continue;
        }
        let Ok(src) = std::fs::read_to_string(&path) else {
            panic!("cannot read bench source");
        };
        assert!(!src.contains("extern"));
        for line in src.lines() {
            if let Some(rest) = line.strip_prefix("pub fn bench_") {
                assert!(
                    rest.contains("(mut b: std.perf.Bencher) -> u64"),
                    "unexpected bench signature: {line}"
                );
                bench_count += 1;
            }
        }
    }
    assert_eq!(bench_count, 40);
    for omitted in [
        "fft_f32",
        "dft_direct_f32",
        "fftn_f32",
        "rfftn_f32",
        "transform_axes_f32",
        "hartley_f32",
        "Complex.add",
        "Error.message",
    ] {
        assert!(
            perf.contains(omitted),
            "missing omission in PERFORMANCE.md: {omitted}"
        );
    }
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
    assert!(text.contains("blood_run check bench"));
    assert!(!text.contains("blood_run bench"));
    assert!(!text.contains("skipped\""));
}

#[test]
fn gitignore_has_blood_stores() {
    let Some(text) = read(".gitignore") else {
        return;
    };
    assert!(text.contains("/blood/.blood/") && text.contains("/blood/*/.blood/"));
}
