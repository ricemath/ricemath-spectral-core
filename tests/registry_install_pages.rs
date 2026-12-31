//! Registry install text stays valid when registry status changes.

use std::fs;
use std::process::Command;

#[cfg(test)]
fn root() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", root())).expect("page is readable")
}

#[test]
fn registry_page_check_rejects_nuget_absence_and_names_the_page() {
    let dir = std::env::temp_dir().join(format!("registry_install_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools")).expect("dir");
    fs::create_dir_all(dir.join("docs/pages")).expect("dir");
    let script = fs::read_to_string(format!("{}/tools/check_pages.py", root())).expect("check");
    fs::write(dir.join("tools/check_pages.py"), script).expect("write check");
    fs::write(
        dir.join("README.md"),
        "**Languages:** test\n<!-- user-page -->\njustanyone.com\nLICENSE-MIT\nLICENSE-APACHE\n\n## Release notes\n\nThe package is not on NuGet yet.\n",
    )
    .expect("write page");
    for name in [
        "docs/pages/functions.md",
        "docs/pages/examples.md",
        "docs/pages/under-construction.md",
    ] {
        fs::write(
            dir.join(name),
            "<!-- user-page -->\n**Languages:** test\njustanyone.com\nLICENSE-MIT\nLICENSE-APACHE\n",
        )
        .expect("write page");
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(&dir)
        .output()
        .expect("python3 starts");
    let _ = fs::remove_dir_all(&dir);
    assert!(!out.status.success(), "bad registry statement must fail");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("README.md: registry availability must not be stated"),
        "{err}"
    );
}

#[test]
fn registry_page_check_passes_on_the_repository() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--self-test"])
        .current_dir(root())
        .output()
        .expect("python3 starts");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root())
        .output()
        .expect("python3 starts");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn install_commands_precede_build_instructions() {
    let excel = read("docs/excel.md");
    let perl = read("docs/perl.md");
    let java = read("java/README.md");
    let csharp = read("csharp/README.md");
    let php = read("php/README.md");
    for (page, install, build) in [
        (
            &excel,
            "npm install @ricemath/spectral-core",
            "node excel/tools/addin.mjs build",
        ),
        (
            &perl,
            "cpanm Math::RiceMath::SpectralCore",
            "cargo build --release -p ricemath-spectral-core-capi",
        ),
        (
            &java,
            "com.ricemath:ricemath-spectral-core:0.1.0",
            "javac --release 22",
        ),
        (
            &csharp,
            "dotnet add package RiceMath.SpectralCore",
            "dotnet build csharp/src/RiceMath.SpectralCore.csproj",
        ),
        (
            &php,
            "composer require ricemath/spectral-core",
            "cargo build --release -p ricemath-spectral-core-capi",
        ),
    ] {
        let install_at = page.find(install).expect("registry install command");
        let build_at = page.find(build).expect("source build command");
        assert!(
            install_at < build_at,
            "install command must come first: {install}"
        );
    }
}
