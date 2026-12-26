//! The platform workflow tests the unpacked crate package, as a user gets it.
//! This file reads the repository, so `Cargo.toml` leaves it out of the package.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
}

fn job(text: &str, name: &str) -> String {
    let start = text.find(&format!("\n  {name}:\n")).expect("job exists");
    let rest = &text[start + 1..];
    let end = rest[1..].find("\n  ").map_or(rest.len(), |_| {
        rest.match_indices("\n  ")
            .skip(1)
            .find(|(i, _)| rest[i + 3..].chars().next().is_some_and(|c| c != ' '))
            .map_or(rest.len(), |(i, _)| i)
    });
    rest[..end].to_string()
}

#[test]
fn release_ci_calls_the_platform_tests() {
    assert!(read(".github/workflows/release-ci.yml").contains("uses: ./.github/workflows/platform-tests.yml"));
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = read(".github/workflows/platform-tests.yml");
    for name in ["native", "musl", "emulated"] {
        let j = job(&text, name);
        assert!(j.contains("cargo package --no-verify --allow-dirty --locked"), "{name}: package step");
        assert!(j.contains("tar -xzf"), "{name}: unpack");
        assert!(j.contains("package-test"), "{name}: target dir");
    }
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = read(".github/workflows/platform-tests.yml");
    for name in ["native", "musl"] {
        assert!(job(&text, name).contains("expected exactly one .crate file"), "{name}");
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
