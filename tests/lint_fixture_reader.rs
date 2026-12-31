//! The report reader returns errors and preserves every valid fixture field.

#[cfg(test)]
mod common;
#[cfg(test)]
#[path = "../examples/support/fixture_reader.rs"]
mod fixture_reader;

#[test]
fn report_rows_keep_all_fixture_fields() -> Result<(), String> {
    let text = include_str!("fixtures/values.tsv");
    for line in text.lines().skip(2) {
        let name = line.split('\t').next().ok_or("missing function")?;
        let checked = fixture_reader::rows(name)?;
        let original = common::rows(name);
        assert_eq!(checked.len(), original.len());
        for (got, want) in checked.iter().zip(&original) {
            assert_eq!(got.args, want.args);
            assert_eq!(got.error, want.error);
            assert_eq!(got.value, want.value);
            assert_eq!(got.scale, want.scale);
        }
    }
    Ok(())
}

#[test]
fn report_reader_rejects_bad_rows() {
    assert!(fixture_reader::rows("missing function").is_err());
    for text in [
        "header\nheader\nprobe",
        "header\nheader\nprobe\targs\t\tvalue\tscale\textra",
        "header\nheader\nprobe\targs\terror\tvalue\tscale",
        "header\nheader\nprobe\targs\t\tvalue\tscale;scale",
    ] {
        assert!(fixture_reader::rows_from(text, "probe").is_err());
    }
}

#[test]
fn report_lists_return_parse_errors() -> Result<(), String> {
    assert!(fixture_reader::list::<f64>("not a number").is_err());
    assert!(fixture_reader::list::<usize>("negative size").is_err());
    assert_eq!(fixture_reader::list::<f64>("")?, Vec::<f64>::new());
    for row in common::rows("dft") {
        let checked = fixture_reader::list::<f64>(row.value)?;
        let original = common::list::<f64>(row.value);
        assert_eq!(
            checked
                .iter()
                .map(|value| value.to_bits())
                .collect::<Vec<_>>(),
            original
                .iter()
                .map(|value| value.to_bits())
                .collect::<Vec<_>>()
        );
    }
    Ok(())
}
