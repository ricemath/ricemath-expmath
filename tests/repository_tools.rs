//! Given/When/Then tests of the skip of the repository tool tests, and of the line ends.

#[path = "common/tools.rs"]
mod tools;

#[test]
fn a_missing_tool_is_reported_as_absent() {
    // Given a machine without a tool, when a tool test asks for it, then the test skips.
    assert!(!tools::present("ricemath-no-such-tool"));
}

#[test]
fn text_files_check_out_with_lf_line_ends() {
    // Given .gitattributes, when git checks out a text file on Windows, then it has LF line ends.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/.gitattributes");
    let attributes = std::fs::read_to_string(path).expect("read .gitattributes");
    assert!(attributes.lines().any(|line| line == "* text=auto eol=lf"));
}
