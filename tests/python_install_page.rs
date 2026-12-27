//! The Python install page: it starts with `pip install pyrmathspectralcore`, keeps the build
//! from the source after it, and does not say that the package is not published.

use std::fs;

#[cfg(test)]
fn root() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

/// The text of the install section: from `## Install` to `## Example`.
#[cfg(test)]
fn install_section(text: &str) -> Option<&str> {
    let start = text.find("\n## Install\n")?;
    let rest = &text[start..];
    let end = rest.find("\n## Example\n")?;
    Some(&rest[..end])
}

/// Checks the install section. Returns the first problem found.
#[cfg(test)]
fn check_install_page(text: &str) -> Result<(), String> {
    let section = install_section(text).ok_or("no install section")?;
    let line = section
        .find("pip install pyrmathspectralcore")
        .ok_or("install section lacks `pip install pyrmathspectralcore`")?;
    let build = section
        .find("### Build from the source")
        .ok_or("install section lacks the build from the source")?;
    if line > build {
        return Err("the pip install line comes after the build from the source".into());
    }
    if text.to_lowercase().contains("not published") {
        return Err("the page says that the package is not published".into());
    }
    Ok(())
}

/// The page, or `None` when the crate was packaged: `python/` is not in the crate package,
/// and the packaged run of the tests then skips these checks.
#[cfg(test)]
fn read_page() -> Option<String> {
    fs::read_to_string(format!("{}/python/README.md", root())).ok()
}

#[test]
fn page_starts_with_the_pip_install_line_before_the_source_build() {
    let Some(page) = read_page() else { return };
    assert_eq!(check_install_page(&page), Ok(()));
}

#[test]
fn page_does_not_say_the_package_is_not_published() {
    let Some(page) = read_page() else { return };
    let text = page.replace("## Install", "## Install\n\nThis package is not published.");
    let err = check_install_page(&text).expect_err("must fail");
    assert!(err.contains("not published"), "{err}");
}

#[test]
fn a_page_without_the_install_line_fails() {
    let Some(page) = read_page() else { return };
    let text = page.replace(
        "pip install pyrmathspectralcore",
        "pip install something-else",
    );
    let err = check_install_page(&text).expect_err("must fail");
    assert!(err.contains("pip install pyrmathspectralcore"), "{err}");
}

#[test]
fn source_build_steps_copy_the_files_that_git_does_not_hold() {
    let Some(page) = read_page() else { return };
    let section = install_section(&page)
        .expect("install section")
        .to_string();
    assert!(section.contains("mkdir -p python/pyrmathspectralcore/_lib"));
    assert!(section.contains("cp NOTICE python/"));
    let mkdir = section.find("mkdir -p").expect("mkdir");
    let copy = section
        .find("cp target/release/")
        .expect("copy of the library");
    assert!(mkdir < copy, "the folder must exist before the copy");
}
