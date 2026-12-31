//! Run the code blocks of the task guides in the repository checkout.

#[test]
fn guide_examples_and_wrong_results() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        eprintln!("guide examples: skipped; the crate package has no guide folder");
        return Ok(());
    }
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/document_examples.py", "--self-test"])
        .current_dir(root)
        .output()?;
    assert!(
        result.status.success(),
        "guide checks failed:\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}
