//! Checked fixture parsing for the validation report.

use core::fmt::Display;
use core::str::FromStr;

/// One row of the generated fixtures.
#[derive(Debug)]
pub(crate) struct Row {
    pub(crate) args: Vec<&'static str>,
    pub(crate) error: &'static str,
    pub(crate) value: &'static str,
    pub(crate) scale: &'static str,
}

/// Read the rows of one function from the generated fixtures.
pub(crate) fn rows(function: &str) -> Result<Vec<Row>, String> {
    rows_from(include_str!("../../tests/fixtures/values.tsv"), function)
}

/// Read and check the rows of one function.
pub(crate) fn rows_from(text: &'static str, function: &str) -> Result<Vec<Row>, String> {
    let found = text
        .lines()
        .skip(2)
        .filter(|line| line.split('\t').next() == Some(function))
        .map(parse_row)
        .collect::<Result<Vec<_>, _>>()?;
    if found.is_empty() {
        return Err(format!("no fixture rows for {function}"));
    }
    Ok(found)
}

/// Check the column count and the fixture rules before using a row.
fn parse_row(line: &'static str) -> Result<Row, String> {
    let [_, args, error, value, scale]: [&str; 5] = line
        .split('\t')
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "fixture row must have five columns".to_string())?;
    let row = Row {
        args: args.split(';').collect(),
        error,
        value,
        scale,
    };
    if row.args.is_empty()
        || (!row.error.is_empty() && !row.value.is_empty())
        || row.scale.contains(';')
    {
        return Err("fixture row has invalid arguments, error, value or scale".to_string());
    }
    Ok(row)
}

/// Parse a comma-separated list, with an error for an invalid item.
pub(crate) fn list<T: FromStr<Err: Display>>(text: &str) -> Result<Vec<T>, String> {
    text.split(',')
        .filter(|item| !item.is_empty())
        .map(|item| {
            item.parse()
                .map_err(|error| format!("item {item:?}: {error}"))
        })
        .collect()
}
