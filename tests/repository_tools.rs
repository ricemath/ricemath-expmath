//! Given/When/Then tests of the skip of the repository tool tests.

#[path = "common/tools.rs"]
mod tools;

#[test]
fn a_missing_tool_is_reported_as_absent() {
    // Given a machine without a tool, when a tool test asks for it, then the test skips.
    assert!(!tools::present("ricemath-no-such-tool"));
}
