//! Given/When/Then tests of the gate step that compares the Python and crate versions.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

mod tool_present;
use tool_present::tool_present;

const GATE: &str = include_str!("../tools/gate.sh");

/// Run the check of `tools/gate.sh` on a small tree with the two given versions.
fn run_check(case: &str, crate_version: &str, python_version: &str) -> Output {
    let (_, rest) = GATE
        .split_once("<<'PY_VERSION'\n")
        .expect("version check in the gate");
    let (script, _) = rest.split_once("\nPY_VERSION\n").expect("end of check");
    let tree = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/python-version-gate")
        .join(format!("{}-{case}", std::process::id()));
    fs::create_dir_all(tree.join("python")).expect("create test tree");
    fs::write(
        tree.join("Cargo.toml"),
        format!("[package]\nversion = \"{crate_version}\"\n"),
    )
    .expect("write manifest");
    fs::write(
        tree.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )
    .expect("write pyproject");
    Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(&tree)
        .output()
        .expect("run version check")
}

#[test]
fn gate_rejects_a_python_version_that_differs_from_the_crate() {
    // Given a pyproject.toml with another version, when the check runs, then it fails.
    if !tool_present("python3", "--version") {
        return;
    }
    for (case, python_version) in [("older", "0.0.9"), ("newer", "0.1.10")] {
        let output = run_check(case, "0.1.1", python_version);
        assert!(!output.status.success(), "{python_version} was accepted");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("differs from Cargo.toml version"), "{error}");
    }
}

#[test]
fn gate_accepts_equal_versions() {
    // Given equal versions, when the check runs, then it passes.
    if !tool_present("python3", "--version") {
        return;
    }
    let output = run_check("equal", "0.1.1", "0.1.1");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
