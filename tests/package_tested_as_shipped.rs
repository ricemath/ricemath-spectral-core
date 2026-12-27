//! The platform workflow tests the unpacked crate package, as a user gets it.
//! This file reads the repository, so `Cargo.toml` leaves it out of the package.

use std::fs;

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
}

#[cfg(test)]
fn job(text: &str, name: &str) -> String {
    let start = text.find(&format!("\n  {name}:\n")).expect("job exists") + 1;
    let rest = &text[start..];
    let mut end = rest.len();
    let mut at = 0;
    for line in rest.split_inclusive('\n') {
        let top =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if at > 0 && top {
            end = at;
            break;
        }
        at += line.len();
    }
    rest[..end].to_string()
}

#[test]
fn release_ci_calls_the_platform_tests() {
    assert!(
        read(".github/workflows/release-ci.yml")
            .contains("uses: ./.github/workflows/platform-tests.yml")
    );
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = read(".github/workflows/platform-tests.yml");
    for name in ["native", "musl", "emulated"] {
        let j = job(&text, name);
        assert!(
            j.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: package step"
        );
        assert!(j.contains("tar -xzf"), "{name}: unpack");
        assert!(j.contains("package-test"), "{name}: target dir");
    }
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = read(".github/workflows/platform-tests.yml");
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let j = job(&read(".github/workflows/platform-tests.yml"), "native");
    assert!(j.contains("cygpath -u"));
}

#[test]
fn cross_config_has_the_qemu_native_runner_for_big_endian_and_ppc() {
    let t = read(".github/cross.toml");
    assert!(t.contains("[target.s390x-unknown-linux-gnu]\nrunner = \"native\""));
    assert!(t.contains("[target.powerpc64le-unknown-linux-gnu]\nrunner = \"native\""));
}

#[test]
fn local_temporary_directory_is_isolated() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let local = root
        .join("target")
        .join(format!("package-local-{}", std::process::id()));
    fs::create_dir_all(&local).unwrap();
    let gate = read("tools/gate.sh");
    let block = gate.split_once("step \"package test:").unwrap().1;
    let block = block.split_once('\n').unwrap().1;
    let block = block.split_once("\nstep ").unwrap().0;
    let result = std::process::Command::new("bash")
        .args(["-euo", "pipefail", "-c", block])
        .current_dir(root)
        .env("TMPDIR", &local)
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .unwrap();
    fs::remove_dir_all(local).unwrap();
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("tests passed"));
}
