//! The user pages: the check passes on the repository, fails for a page without the footer,
//! and the quick start of `README.md` gives the output that the page shows.

use std::fs;
use std::process::Command;

use ricemath_spectral_core::{Complex, Direction, Norm, dft_direct};

#[cfg(test)]
fn root() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

#[test]
fn check_pages_passes_on_the_repository() {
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
fn check_pages_fails_for_a_page_without_the_footer_and_names_it() {
    let dir = std::env::temp_dir().join(format!("user_pages_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools")).expect("dir");
    fs::create_dir_all(dir.join("docs/pages")).expect("dir");
    let src = fs::read_to_string(format!("{}/tools/check_pages.py", root())).expect("script");
    fs::write(dir.join("tools/check_pages.py"), src).expect("write");
    fs::write(
        dir.join("README.md"),
        "# t\n\n**Languages:** x\n\n<!-- user-page -->\n",
    )
    .expect("write");
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(&dir)
        .output()
        .expect("python3 starts");
    let _ = fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("README.md: missing: justanyone.com"), "{err}");
}

#[test]
fn readme_has_its_sections_and_no_work_text() {
    let text = fs::read_to_string(format!("{}/README.md", root())).expect("README");
    assert!(text.starts_with("# ricemath-spectral-core\n"));
    for part in [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Release notes",
    ] {
        assert!(text.contains(part), "missing {part}");
    }
    assert!(!text.contains("PLAN.md") && !text.contains("## Status"));
}

#[test]
fn quick_start_prints_what_the_readme_shows() {
    let x = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)];
    let mut out = [Complex::ZERO; 2];
    dft_direct(&x, Direction::Forward, Norm::Backward, &mut out).expect("transform");
    let shown: Vec<String> = out
        .iter()
        .map(|v| format!("{:.3} {:.3}", v.re, v.im))
        .collect();
    assert_eq!(shown, ["3.000 0.000", "-1.000 -0.000"]);
    let text = fs::read_to_string(format!("{}/README.md", root())).expect("README");
    assert!(text.contains("```text\n3.000 0.000\n-1.000 -0.000\n```"));
}
