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
    let script = fs::read_to_string(format!("{}/tools/check_pages.py", root())).expect("check");
    assert!(script.contains("registry availability must not be stated"));
    assert!(script.contains("test.md"));
    assert!(script.contains("The package is not on NuGet yet."));
}

#[test]
fn registry_page_check_passes_on_the_repository() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--self-test"])
        .current_dir(root())
        .output()
        .expect("python3 starts");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root())
        .output()
        .expect("python3 starts");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn install_commands_precede_build_instructions() {
    let excel = read("docs/excel.md");
    let perl = read("docs/perl.md");
    let java = read("java/README.md");
    let csharp = read("csharp/README.md");
    for (page, install, build) in [
        (&excel, "npm install @ricemath/spectral-core", "node excel/tools/addin.mjs build"),
        (&perl, "cpanm Math::RiceMath::SpectralCore", "cargo build --release -p ricemath-spectral-core-capi"),
        (&java, "com.ricemath:ricemath-spectral-core:0.1.0", "javac --release 22"),
        (&csharp, "dotnet add package RiceMath.SpectralCore", "dotnet build csharp/src/RiceMath.SpectralCore.csproj"),
    ] {
        let install_at = page.find(install).expect("registry install command");
        let build_at = page.find(build).expect("source build command");
        assert!(install_at < build_at, "install command must come first: {install}");
    }
}
