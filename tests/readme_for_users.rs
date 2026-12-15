//! Checks that README.md, the crate page on crates.io, is written for Rust users.

const README: &str = include_str!("../README.md");
const LIB: &str = include_str!("../src/lib.rs");

const FUNCTIONS: [&str; 15] = [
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

fn heading_line(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_name_languages_line_and_description() {
    // Given the README, when its start is read, then the name, the Languages line and a plain
    // description come before Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-expmath"));
    assert_eq!(lines.next(), Some(""));
    let languages = lines.next().unwrap_or_default();
    assert!(
        languages.starts_with("**Languages:** [Rust]("),
        "{languages}"
    );
    let install = heading_line("## Install").expect("## Install");
    let description = README.find("is a library of tools for number puzzles");
    assert!(description.is_some_and(|at| at < README.find("## Install").unwrap_or(0)));
    assert!(install > 3);
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when headings are found, then they come in the order of the page plan.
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
    // Given the README, when it is searched, then no text about repository work, a progress table
    // or a publish state is found.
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
        "not yet published",
        "PLAN.md",
        "fixture",
        "mutants",
        "lint standard",
        "route O",
        "route X",
        "| Progress",
        "| Status |",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_has_a_complete_section_for_each_function() {
    // Given the README and the crate root, when each public function is searched, then it has
    // a section with plain words, call, inputs, result, errors, example and method in order.
    let labels = [
        "- **In plain words:**",
        "- **Call:**",
        "- **Inputs:**",
        "- **Result:**",
        "- **Errors:**",
        "- **Example:**",
        "- **Method:**",
    ];
    for name in FUNCTIONS {
        assert!(LIB.contains(name), "{name} is not in src/lib.rs");
        let heading = format!("### `{name}`\n");
        let start = README
            .find(&heading)
            .unwrap_or_else(|| panic!("no section for {name}"));
        let rest = &README[start + heading.len()..];
        let section = rest.split("\n### ").next().unwrap_or(rest);
        let section = section.split("\n## ").next().unwrap_or(section);
        let mut at = 0;
        for label in labels {
            let found = section[at..]
                .find(label)
                .unwrap_or_else(|| panic!("{name}: no {label}"));
            at += found + label.len();
        }
        assert!(
            section.contains("| Name | Type | Unit | Meaning | Limits |"),
            "{name}"
        );
        assert!(section.contains(&format!("pub fn {name}")), "{name}");
        assert!(
            README.contains(&format!("](#{name})")),
            "no index link for {name}"
        );
    }
}

#[test]
fn readme_has_release_notes_footer_and_licence() {
    // Given the README, when it is searched, then it has release notes with dates, the footer with
    // justanyone.com, the copyright and the licence, and the page mark.
    let notes = &README[README.find("## Release notes").expect("release notes")..];
    assert!(notes.contains("0.1.2 (2026-12-14)"));
    assert!(notes.contains("0.1.1 (2026-12-08)"));
    assert!(notes.contains("0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.1 (").unwrap_or(0) < notes.find("0.1.0 (").unwrap_or(0));
    assert!(notes.contains("CHANGELOG.md"));
    assert!(README.contains("## Help"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("[MIT licence]("));
    assert!(README.contains("[Apache Licence 2.0]("));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given the README, when its links are read, then each is an https link or a # link.
    for suffix in README.split("](").skip(1) {
        let link = suffix.split(')').next().unwrap_or_default();
        assert!(
            link.starts_with("https://") || link.starts_with('#'),
            "relative link {link}"
        );
    }
}
