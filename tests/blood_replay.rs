//! Given/When/Then checks of the offline Rust table source and native replay contract.
use std::{fs, path::PathBuf};

fn text(path: &str) -> Option<String> {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)).ok()
}

#[test]
fn rust_case_coverage_and_representation() {
    // Given the deferred batch module, when the example is read, then it covers Error variants only.
    let Some(source) = text("examples/blood_table.rs") else {
        panic!("Rust reference example is required");
    };
    assert!(source.contains("Error::InvalidInput"));
    assert!(source.contains("Error::NoValue"));
    assert!(!source.contains("read_to_string"));
    assert!(!source.contains("include_str!"));
    assert!(!source.contains("std::fs"));
    assert!(source.contains("{error}"));
    assert!(source.contains("\\t"));
}

#[test]
fn successful_native_replay_and_damaged_tables_are_checked_in_gate() {
    // Given the gate step, when inspected, then clean and six damaged-table routes are mandatory.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("blood")
        .exists()
    {
        eprintln!("blood_replay skipped: blood/ is not in this package");
        return;
    }
    let Some(step) = text("tools/gate.d/50-blood.sh") else {
        panic!("Blood replay gate step is required");
    };
    for required in [
        "blood check",
        "blood test",
        "blood lint",
        "blood build check.main",
        "--example blood_table",
        "ulimit -v 8388608",
        "BLOOD_TOOLCHAIN_AUTO=0",
        "BLOOD_OFFLINE=1",
        "removed",
        "duplicated",
        "bit",
        "unknown",
        "missing",
        "reason",
        "ERROR: the Blood functions and the table",
    ] {
        assert!(step.contains(required), "missing {required}");
    }
}

#[test]
fn replay_guardrails_and_deferred_dependencies() {
    // Given missing Padé math, when the workspace is read, then batch has no private stand-ins.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("blood").exists() {
        eprintln!("blood_replay skipped: blood/ is not in this package");
        return;
    }
    assert!(!root.join("blood/expmath/batch.blood").exists());
    let source = text("blood/expmath/error.blood").unwrap();
    assert!(source.contains("pub enum Error"));
    assert!(!source.contains("extern"));
    let replay = text("blood/check/check.blood").unwrap();
    assert!(replay.contains("ERROR: the Blood functions and the table"));
    assert!(!replay.contains("libc"));
}
