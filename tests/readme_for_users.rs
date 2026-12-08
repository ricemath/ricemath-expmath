//! Checks that README.md, the crate page on crates.io, is written for Rust users.

const README: &str = include_str!("../README.md");

fn heading_line(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_crate_name_and_description() {
    // Given the README, when its first lines are read, then the crate name and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-expmath"));
    assert_eq!(lines.next(), Some(""));
    let intro = lines.next().unwrap_or_default();
    assert!(intro.starts_with("This crate calculates"), "{intro}");
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when headings are found, then Install, Example and Citations come in this order.
    let install = heading_line("## Install").expect("## Install");
    let example = heading_line("## Example").expect("## Example");
    let citations = heading_line("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    if let Some(other) = heading_line("## Other languages") {
        assert!(example < other, "## Other languages must follow ## Example");
    }
    let install_text = &README[README.find("## Install").unwrap_or(0)..];
    let cargo_add = install_text
        .find("cargo add ricemath-expmath")
        .expect("cargo add line");
    assert!(cargo_add < install_text.find("## Example").unwrap_or(usize::MAX));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no text about repository work or publish state is found.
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
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_lists_each_language_with_status_and_link() {
    // Given the README, when Other languages is read, then each language has a header, a status and a link.
    let other = heading_line("## Other languages").expect("## Other languages");
    let lines: Vec<&str> = README.lines().collect();
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut previous = other;
    for (heading, document) in languages {
        let at = heading_line(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > previous, "{heading} is out of order");
        previous = at;
        let section: Vec<&str> = lines[at + 1..]
            .iter()
            .take_while(|line| !line.starts_with('#'))
            .copied()
            .collect();
        let status = section
            .iter()
            .find(|line| line.starts_with("Status: "))
            .unwrap_or_else(|| panic!("no status for {heading}"));
        assert!(
            *status == "Status: complete, not yet published." || *status == "Status: partial.",
            "{status}"
        );
        let link = format!("See [{document}]({document}).");
        assert!(section.contains(&link.as_str()), "no link for {heading}");
    }
}
