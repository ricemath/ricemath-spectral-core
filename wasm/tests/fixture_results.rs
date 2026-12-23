//! The fixture results program: the count, the line format, the exceptions and equal runs.

#[path = "../examples/fixture_results.rs"]
mod program;

/// Keeps `main` in use: the program is the same file as the example.
const _: fn() -> std::process::ExitCode = program::main;

/// The number of data rows of the fixture file.
fn fixture_rows() -> usize {
    include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
        .filter(|l| !l.is_empty())
        .count()
}

#[test]
fn every_row_has_one_line_and_end_has_the_count() {
    let rendered = program::render().unwrap();
    assert!(rendered.mismatches.is_empty(), "{:?}", rendered.mismatches);
    let lines: Vec<&str> = rendered.text.lines().collect();
    let r_lines = lines.iter().filter(|l| l.starts_with("R\t")).count();
    assert_eq!(r_lines + program::EXCEPTIONS.len(), fixture_rows());
    assert_eq!(
        lines.last().copied(),
        Some(format!("END\t{r_lines}").as_str())
    );
    assert_eq!(lines.len(), r_lines + 1);
}

#[test]
fn the_list_of_exceptions_is_exact() {
    assert_eq!(program::EXCEPTIONS.as_slice(), []);
}

#[test]
fn each_line_has_eight_fields() {
    let rendered = program::render().unwrap();
    for line in rendered.text.lines().filter(|l| l.starts_with("R\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "{line}");
        assert!(["f64", "f32", "text"].contains(&f[1]), "{line}");
        assert!(f[2].parse::<usize>().is_ok(), "{line}");
        assert!(f[3].contains(':'), "{line}");
        assert!(f.iter().all(|x| !x.is_empty()), "{line}");
        assert_eq!(f[6], "0", "{line}");
        assert_eq!(f[7], "-", "{line}");
    }
}

#[test]
fn two_runs_give_equal_text() {
    let a = program::render().unwrap();
    let b = program::render().unwrap();
    assert_eq!(a.text, b.text);
}
