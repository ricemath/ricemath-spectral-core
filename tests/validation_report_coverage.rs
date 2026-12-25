//! Each documented function is in the validation report or in `NOT_IN_REPORT` with a reason.

/// Documented functions with no reference rows of their own, each with the reason.
const NOT_IN_REPORT: [(&str, &str); 22] = [
    (
        "dft_direct_u",
        "uncertainty variant: checked against the direct sum; its rows are reported as dft_u",
    ),
    ("fft_scratch_len", "helper: returns a buffer size"),
    (
        "fft_u",
        "uncertainty variant: checked against the direct sum; its rows are reported as dft_u",
    ),
    (
        "rfft_u",
        "uncertainty variant: checked against the direct sum, no rows of its own",
    ),
    (
        "irfft_u",
        "uncertainty variant: checked against the direct sum, no rows of its own",
    ),
    ("real_scratch_len", "helper: returns a buffer size"),
    (
        "real_transform_u",
        "uncertainty variant: checked against the direct sum, no rows of its own",
    ),
    (
        "hartley",
        "checked by the definition and the inverse only, no reference rows",
    ),
    (
        "mdct",
        "checked by the definition and overlap-add only, no reference rows",
    ),
    (
        "walsh_hadamard",
        "checked by the definition and the inverse only, no reference rows",
    ),
    ("fftn_scratch_len", "helper: returns a buffer size"),
    (
        "fftn_u",
        "uncertainty variant: checked against the direct sum, no rows of its own",
    ),
    ("rfftn_scratch_len", "helper: returns a buffer size"),
    ("irfftn_scratch_len", "helper: returns a buffer size"),
    (
        "rfftn",
        "checked against fftn on the half spectrum, no reference rows of its own",
    ),
    (
        "rfftn_u",
        "uncertainty variant: checked against fftn_u, no rows of its own",
    ),
    (
        "irfftn",
        "checked by round trip and fftn on the half spectrum, no reference rows",
    ),
    (
        "irfftn_u",
        "uncertainty variant: checked against fftn_u, no rows of its own",
    ),
    (
        "fftshift",
        "checked against known numpy results and as an inverse of ifftshift, no reference rows",
    ),
    (
        "ifftshift",
        "checked against known numpy results and as an inverse of fftshift, no reference rows",
    ),
    (
        "transform_axes_scratch_len",
        "helper: returns a buffer size",
    ),
    (
        "transform_axes_u",
        "uncertainty variant: checked against the direct sum, no rows of its own",
    ),
];

/// More names with no reference rows: the batch functions.
const BATCH: [&str; 3] = ["fft_batch_scratch_len", "fft_batch", "fft_batch_u"];

#[cfg(test)]
fn documented() -> Vec<&'static str> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        .collect()
}

#[cfg(test)]
fn in_report() -> Vec<&'static str> {
    include_str!("../docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"name\":\"").nth(1))
        .filter_map(|l| l.split('"').next())
        .collect()
}

#[cfg(test)]
fn listed(name: &str) -> bool {
    NOT_IN_REPORT
        .iter()
        .any(|(n, why)| *n == name && !why.is_empty())
        || BATCH.contains(&name)
}

#[test]
fn every_documented_function_is_reported_or_listed_with_a_reason() {
    let report = in_report();
    let docs = documented();
    assert!(docs.len() > 20, "functions.md has no function sections");
    for name in docs {
        assert!(
            report.contains(&name) || listed(name),
            "{name} is neither in docs/validation-report.json nor in NOT_IN_REPORT"
        );
    }
}

#[test]
fn a_name_in_the_report_is_not_in_the_list() {
    let report = in_report();
    for (name, _) in NOT_IN_REPORT {
        assert!(
            !report.contains(&name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
    }
    for name in BATCH {
        assert!(
            !report.contains(&name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
    }
}

#[test]
fn the_functions_with_reference_rows_are_in_the_report() {
    let report = in_report();
    for name in [
        "dft_direct",
        "fft",
        "irfft",
        "inverse_real_transform",
        "transform_axes",
    ] {
        assert!(report.contains(&name), "{name} is not in the report");
    }
}
