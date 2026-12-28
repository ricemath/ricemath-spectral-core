//! The `NuGet` workflow: pinned actions, tag-only publish, and the package metadata.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
}

#[test]
fn nuget_workflow_pins_actions_and_publishes_only_on_a_version_tag() {
    let wf = read(".github/workflows/nuget.yml");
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
    assert!(wf.contains("name: nuget-package"));
    assert!(wf.contains("bash csharp/pack.sh"));
    for forbidden in ["environment:", "secrets.", "nuget push", "NUGET_API_KEY"] {
        assert!(!wf.contains(forbidden), "publish text: {forbidden}");
    }
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(wf.contains(rid), "missing {rid}");
    }
}

#[test]
fn nuget_package_metadata_has_the_fields_and_the_cargo_version() {
    let proj = read("csharp/src/RiceMath.SpectralCore.csproj");
    let cargo = read("Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|l| l.strip_suffix('"'))
        .expect("version");
    assert!(proj.contains(&format!("<Version>{version}</Version>")));
    for field in [
        "<PackageId>RiceMath.SpectralCore</PackageId>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "<RepositoryUrl>",
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>",
    ] {
        assert!(proj.contains(field), "missing {field}");
    }
    assert!(!proj.contains("<PackageReference"));
    assert!(proj.contains("<Authors>Kevin J. Rice</Authors>"));
    assert!(proj.contains("<GenerateDocumentationFile>true"));
    assert!(proj.contains("PackagePath=\"runtimes\""));
}

#[test]
fn gate_runs_the_pack_script_and_the_script_replays_the_fixtures() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains("bash csharp/pack-test.sh"));
    assert!(read("csharp/pack-test.sh").contains("pack.sh"));
    let pack = read("csharp/pack.sh");
    assert!(pack.contains("dotnet pack csharp/src"));
    assert!(pack.contains("PackageReplay.dll"));
    assert!(pack.contains("unset RICEMATH_SPECTRAL_CORE_LIB"));
}
