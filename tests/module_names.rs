//! The final names and fixed fields of the Go module and the Ada crate.
//!
//! A folder that is not in the package (the crate file has no go/ or ada/) makes its
//! check print a message and pass. A folder that is there must hold the file and the names.

use std::fs;
use std::path::Path;

#[test]
fn go_module_and_package_have_their_final_names() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("go").is_dir() {
        println!("go/ is not in this package: no check");
        return;
    }
    let read = |p: &str| fs::read_to_string(root.join(p)).expect("go file is readable");
    let go_mod = read("go/go.mod");
    assert!(
        go_mod.starts_with("module ricemath.com/spectral-core\n"),
        "go/go.mod has the module path ricemath.com/spectral-core"
    );
    assert!(
        !go_mod.contains("\nrequire"),
        "go/go.mod has no require line"
    );
    let doc = read("go/doc.go");
    assert!(
        doc.contains("\npackage spectralcore\n"),
        "go/doc.go is package spectralcore"
    );
    assert!(
        doc.contains("// Package spectralcore finds"),
        "go/doc.go has the package comment"
    );
    assert!(doc.contains("Example:"), "go/doc.go has one example");
    assert!(
        doc.contains("docs/go.md"),
        "go/doc.go names where the functions are listed"
    );
    let readme = read("go/README.md");
    assert!(
        readme.contains("Module path: `ricemath.com/spectral-core`"),
        "go/README.md module path"
    );
    assert!(
        readme.contains("Package name: `spectralcore`"),
        "go/README.md package name"
    );
}

#[test]
fn ada_crate_has_its_final_name_and_fixed_fields() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("ada").is_dir() {
        println!("ada/ is not in this package: no check");
        return;
    }
    let toml = fs::read_to_string(root.join("ada/alire.toml")).expect("ada/alire.toml is readable");
    for line in [
        "name = \"ricemath_spectral_core\"",
        "version = \"0.1.0\"",
        "authors = [\"Kevin J. Rice\"]",
        "licenses = \"MIT OR Apache-2.0\"",
        "website = \"https://ricemath.com/spectralcore\"",
    ] {
        assert!(
            toml.lines().any(|l| l == line),
            "ada/alire.toml has the line {line}"
        );
    }
    assert!(
        root.join("ada/src/ricemath_spectral_core.ads").is_file(),
        "ada/src/ricemath_spectral_core.ads is the package file"
    );
}
