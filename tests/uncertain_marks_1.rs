//! The functions of the task UNCERTAIN-REST-1 have a form with uncertainty or a reason in the list.
#![cfg(test)]

use std::fs;
use std::path::Path;

const FUNCTIONS: [(&str, &str); 8] = [
    ("axes", "fftfreq"),
    ("axes", "rfftfreq"),
    ("cosine", "inverse_real_transform"),
    ("trig", "imdct"),
    ("trig", "inverse_hartley"),
    ("trig", "inverse_walsh_hadamard"),
    ("trig", "mdct"),
    ("trig", "walsh_hadamard"),
];

#[test]
fn no_function_has_to_do_as_reason() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !dir.is_dir() {
        eprintln!("docs/number-forms/ is absent: nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = fs::read_to_string(dir.join(format!("{module}.tsv"))).unwrap();
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name} has no line"));
        let reason = line
            .split('\t')
            .nth(8)
            .unwrap_or_else(|| panic!("{module}::{name} has no reason column"));
        assert!(!reason.contains("to do"), "{module}::{name} says to do");
    }
}
