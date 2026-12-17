//! The skip of the tests of the repository tools. Some machines do not have the tools that these
//! tests start. Library tests do not use this file and never skip.

use std::io::Write as _;
use std::process::Command;

/// True when `program --version` runs. Otherwise it prints the reason of the skip.
pub(crate) fn present(program: &str) -> bool {
    let found = Command::new(program)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    if !found {
        writeln!(
            std::io::stderr(),
            "SKIPPED: this test of a repository tool needs {program}, which does not run here"
        )
        .expect("write the skip reason");
    }
    found
}
