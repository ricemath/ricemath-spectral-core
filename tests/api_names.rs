//! The names of the plain public functions: each one is in the pins and in the edge test.
//! A name that is not there needs a row in the test. The list of the validation report has its own test in
//! `tests/validation_report_coverage.rs`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_spectralcore_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 6] = ["_u", "_propagate", "_f32", "_batch", "_exact", "_u_f32"];

#[cfg(test)]
fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

#[cfg(test)]
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// Only generated functions are omitted from the manual pin and edge lists.
#[cfg(test)]
fn generated_functions() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    ["src/generated", "capi/src/generated"]
        .into_iter()
        .flat_map(|folder| fs::read_dir(root.join(folder)).into_iter().flatten())
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .flat_map(|text| {
            text.split("fn ")
                .skip(1)
                .filter_map(|tail| words(tail).next())
                .map(|name| name.strip_prefix(PREFIX).unwrap_or(name).to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The plain functions of the C header; empty in the crate package.
#[cfg(test)]
fn plain_functions() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include");
    let header: String = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect();
    let all: BTreeSet<&str> = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name))
        .filter(|name| words(name).count() == 1)
        .collect();
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    let generated = generated_functions();
    all.iter()
        .filter(|name| !second(name) && !generated.contains(**name))
        .map(ToString::to_string)
        .collect()
}

#[cfg(test)]
fn missing(text: &str) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()))
        .collect()
}

#[test]
fn each_function_has_a_pin_and_an_edge_test() {
    for (what, text) in [
        ("tests/plain_api.rs", read("tests/plain_api.rs")),
        ("tests/edge_inputs.rs", read("tests/edge_inputs.rs")),
    ] {
        let lost = missing(&text);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}

#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}
