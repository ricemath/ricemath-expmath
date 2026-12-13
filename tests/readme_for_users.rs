//! Checks that README.md, the crate page on crates.io, is written for Rust users.

const README: &str = include_str!("../README.md");

fn heading_line(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_crate_name_languages_and_description() {
    // Given the README, when its start is read, then the name, the Languages line and a description come before Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-expmath"));
    assert_eq!(lines.next(), Some(""));
    let languages = lines.next().unwrap_or_default();
    assert!(
        languages.starts_with("**Languages:** [Rust]("),
        "{languages}"
    );
    let install = heading_line("## Install").expect("## Install");
    let description = README
        .lines()
        .take(install)
        .skip(3)
        .find(|line| line.contains("is a library"))
        .expect("plain description before Install");
    assert!(description.contains("`ricemath-expmath`"));
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when headings are found, then the sections come in the planned order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut previous = 0;
    for heading in order {
        let at = heading_line(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > previous, "{heading} is out of order");
        previous = at;
    }
    assert!(heading_line("## Other languages").is_none());
    let install_text = &README[README.find("## Install").unwrap_or(0)..];
    let cargo_add = install_text
        .find("cargo add ricemath-expmath")
        .expect("cargo add line");
    assert!(cargo_add < install_text.find("## Quick start").unwrap_or(usize::MAX));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no text about repository work is found.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "fixture",
        "PLAN.md",
        "not yet published",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_has_dated_release_notes_and_the_footer() {
    // Given the README, when it is searched, then it has dated release notes, the footer and the user-page mark.
    assert!(README.contains("### 0.1.1 (2026-12-08)"));
    assert!(README.contains("### 0.1.0 (2026-12-08)"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("Licensed under the"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_has_a_section_for_each_function_in_the_fixed_form() {
    // Given the root functions, when the README is read, then each has a section with every part.
    let functions = [
        "cf_terms",
        "convergents",
        "cf_value",
        "best_rational",
        "rational_within",
        "sqrt_cf",
        "pell",
        "pade",
        "pade_eval",
        "pslq",
        "lll_reduce",
        "constant",
        "constant_dd",
        "find_poly",
        "identify_linear",
    ];
    for name in functions {
        let heading = format!("### `{name}`");
        let start = README
            .find(&format!("\n{heading}\n"))
            .expect("function section");
        let rest = &README[start + heading.len() + 2..];
        let section = rest.split("\n### ").next().unwrap_or(rest);
        for part in [
            "- **In plain words:** ",
            "- **Call:**",
            "- **Inputs:**",
            "| Name | Type | Unit | Meaning | Limits |",
            "- **Result:** ",
            "- **Errors:** ",
            "- **Example:**",
            "- **Method:** ",
        ] {
            assert!(section.contains(part), "{name}: missing {part:?}");
        }
        assert!(
            README.contains(&format!("](#{name})")),
            "{name}: no index link"
        );
    }
}
