//! Given/When/Then: the review gate scope rules pass their own self-test.
//!
//! Given `tools/gate_scope.py` exists, when it runs with --self-test, then it exits 0.
//! When python3 or the file is not there (the crate package has no tools/), the test passes
//! with a message.

use std::path::PathBuf;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope self-test skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(out) = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(&root)
        .output()
    else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("gate_scope self-test skipped: python3 is not installed");
        return;
    };
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
