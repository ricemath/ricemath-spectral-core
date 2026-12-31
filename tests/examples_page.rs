//! The examples page: each example file and its output equal the text on `docs/pages/examples.md`.

use std::path::PathBuf;
use std::process::Command;

const NAMES: [&str; 3] = ["daily_tone", "daily_error_bars", "daily_cosine"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The text of the first fenced block with this language after `start`, and the end of the block.
fn block(text: &str, start: usize, lang: &str) -> (String, usize) {
    let open = format!("```{lang}\n");
    let from = start + text[start..].find(&open).expect("block is missing") + open.len();
    let len = text[from..].find("```").expect("block is not closed");
    (text[from..from + len].to_string(), from + len)
}

fn example_run(name: &str) -> std::process::Output {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    Command::new(cargo)
        .args(["run", "--offline", "--quiet", "--example", name])
        .current_dir(root())
        .output()
        .unwrap()
}

#[test]
fn each_example_on_the_page_is_the_file_and_prints_the_text() {
    let page = std::fs::read_to_string(root().join("docs/pages/examples.md")).unwrap();
    let mut at = 0;
    for name in NAMES {
        let (code, next) = block(&page, at, "rust");
        let (shown, end) = block(&page, next, "text");
        at = end;
        let file = std::fs::read_to_string(root().join(format!("examples/{name}.rs"))).unwrap();
        assert_eq!(
            code, file,
            "{name}: the code on the page differs from the file"
        );
        let run = example_run(name);
        assert!(run.status.success(), "{name}: the example failed");
        assert_eq!(
            shown,
            String::from_utf8(run.stdout).unwrap(),
            "{name}: output differs"
        );
    }
}

#[test]
fn the_page_has_at_least_three_examples() {
    let page = std::fs::read_to_string(root().join("docs/pages/examples.md")).unwrap();
    assert!(page.matches("\n## Example ").count() >= 3);
}
