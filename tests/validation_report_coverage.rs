//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. A name in both gives an error.

/// Functions that are documented but have no reference rows of their own, with the reason.
/// A function with an error outside its tolerance goes here with the words "open fault".
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "batch_kernel",
        "reports the active implementation; no reference values, checked by property only",
    ),
    (
        "pade_eval_batch",
        "a lane gives the bits of `pade_eval`; checked by lane equality, not by reference values",
    ),
    (
        "series_reciprocal_batch",
        "a lane gives the bits of `series_reciprocal`; checked by lane equality, not by reference values",
    ),
];

const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const REPORT: &str = include_str!("../docs/validation-report.json");

/// The names of the `### name` sections of the functions page.
fn documented() -> Vec<&'static str> {
    FUNCTIONS
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::trim)
        .collect()
}

/// The names in the report, without duplicates.
fn reported() -> Vec<&'static str> {
    let mut names: Vec<&str> = REPORT
        .lines()
        .filter_map(|l| l.split("\"name\": \"").nth(1))
        .filter_map(|r| r.split('"').next())
        .collect();
    names.dedup();
    names
}

#[test]
fn every_documented_function_is_reported_or_listed() {
    let report = reported();
    let missing: Vec<_> = documented()
        .into_iter()
        .filter(|f| !report.contains(f) && !NOT_IN_REPORT.iter().any(|(n, _)| n == f))
        .collect();
    assert!(
        missing.is_empty(),
        "documented, not in the report, not in NOT_IN_REPORT: {missing:?}"
    );
}

#[test]
fn a_listed_name_is_not_in_the_report_and_has_a_reason() {
    let report = reported();
    let docs = documented();
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(docs.contains(name), "{name} has no section in functions.md");
        assert!(reason.len() > 10, "{name} has no reason");
    }
}

#[test]
fn each_reported_function_has_both_types() {
    for name in reported() {
        for kind in ["f64", "f32"] {
            let key = format!("\"name\": \"{name}\", \"type\": \"{kind}\"");
            assert_eq!(REPORT.matches(&key).count(), 1, "{key}");
        }
    }
}
