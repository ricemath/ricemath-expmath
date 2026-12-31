//! Given/When/Then regression tests for lint standard v1 enforcement.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

mod tool_present;
use tool_present::tool_present;

static NEXT_CASE: AtomicUsize = AtomicUsize::new(0);

// The word is split so that this file holds no lint exception of its own.
const GOOD_LIB: &str = concat!(
    "#![cfg_attr(not(feature = \"simd\"), forbid(unsafe_code))]\n",
    "#![cfg_attr(feature = \"simd\", deny(unsafe_code))]\n",
    "#[cfg(feature = \"simd\")]\n",
    "#[cfg_attr(any(target_arch = \"x86_64\", target_arch = \"aarch64\"), ex",
    "pect(unsafe_code, reason = \"SIMD kernels: std::arch intrinsics, ",
    "scalar kernels are the reference\"))]\n",
    "mod simd;\n",
);

struct LintTree(PathBuf);

impl LintTree {
    fn new() -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let tree = Self(root.join("target/lint-standard-tests").join(format!(
            "{}-{}",
            std::process::id(),
            NEXT_CASE.fetch_add(1, Ordering::Relaxed)
        )));
        for folder in ["src", "tools/lint", ".cargo"] {
            fs::create_dir_all(tree.0.join(folder)).expect("create test tree");
        }
        for file in [
            "tools/lint/check_lints.py",
            "tools/lint/clippy.toml",
            "tools/lint/ruff.toml",
            "tools/lint/clang-tidy.yaml",
            "tools/lint/tsconfig.lint.json",
            ".cargo/config.toml",
        ] {
            fs::copy(root.join(file), tree.0.join(file)).expect("copy lint configuration");
        }
        let cargo = fs::read_to_string(root.join("Cargo.toml")).expect("read manifest");
        tree.write(
            "Cargo.toml",
            &cargo.replace("members = [\"capi\"]", "members = []"),
        );
        tree.write("src/lib.rs", GOOD_LIB);
        tree.write("tools/lint/baseline.txt", "# Only shrinks.\nsrc/lib.rs 1\n");
        tree.write(
            "tools/lint/ruff-baseline.toml",
            "extend = \"ruff.toml\"\n[lint.extend-per-file-ignores]\n",
        );
        tree
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.0.join(file), text).expect("write test input");
    }

    fn check(&self) -> Output {
        Command::new("python3")
            .args(["-I", "tools/lint/check_lints.py"])
            .current_dir(&self.0)
            .output()
            .expect("run lint checker")
    }

    fn rejects(&self, diagnostic: &str) {
        let output = self.check();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let text = String::from_utf8(output.stdout).expect("UTF-8 diagnostic");
        assert!(text.contains(diagnostic), "{text}");
    }
}

impl Drop for LintTree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("clean test tree");
    }
}

#[test]
fn standard_configuration_passes() {
    // Given the v1 configuration, when checked, then the checker succeeds.
    if !tool_present("python3", "--version") {
        return;
    }
    let output = LintTree::new().check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn weakened_workspace_and_package_lints_fail() {
    // Given weakened workspace or local package lints, when checked, then R1 rejects them.
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = LintTree::new();
    let original = fs::read_to_string(tree.0.join("Cargo.toml")).expect("read manifest");
    tree.write(
        "Cargo.toml",
        &original.replace(
            "pedantic = { level = \"deny\", priority = -1 }",
            "pedantic = \"warn\"",
        ),
    );
    tree.rejects("[workspace.lints.clippy] differs from v1");
    tree.write(
        "Cargo.toml",
        &original.replace(
            "[lints]\nworkspace = true",
            "[lints.rust]\nmissing_docs = \"warn\"",
        ),
    );
    tree.rejects("needs [lints] workspace = true");
}

#[test]
fn unsafe_policy_changes_fail() {
    // Given a changed unsafe policy, when checked, then R1 rejects it.
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = LintTree::new();
    let expect_line = GOOD_LIB.lines().nth(3).expect("expect line");
    tree.write("src/other.rs", &format!("{expect_line}\nfn probe() {{}}\n"));
    tree.rejects("exactly one expect(unsafe_code");
    tree.write("src/other.rs", "");
    tree.write("src/lib.rs", "#![deny(unsafe_code)]\n");
    tree.rejects("a bare unsafe_code attribute");
    tree.write(
        "src/lib.rs",
        &GOOD_LIB.replace("#[cfg(feature = \"simd\")]\n#[", "#["),
    );
    tree.rejects("needs the three lines of the simd module declaration");
    let without_deny =
        GOOD_LIB.replace("#![cfg_attr(feature = \"simd\", deny(unsafe_code))]\n", "");
    tree.write("src/lib.rs", &without_deny);
    tree.rejects("needs exactly one #![cfg_attr(feature = \"simd\", deny(unsafe_code))]");
}

#[test]
fn changed_configuration_fails() {
    // Given changed canonical texts or compiler options, when checked, then R2 rejects them.
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = LintTree::new();
    tree.write(
        "tools/lint/clippy.toml",
        "cognitive-complexity-threshold = 21\n",
    );
    tree.rejects("tools/lint/clippy.toml: differs from the text");
    tree.write(
        "tools/lint/tsconfig.lint.json",
        "{\"compilerOptions\":{\"strict\":false}}",
    );
    tree.rejects("compilerOptions differ");
}

#[test]
fn forbidden_attributes_and_missing_reasons_fail() {
    // Given forbidden attributes including cfg_attr, when checked, then R3 rejects them.
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = LintTree::new();
    for attribute in [
        "allow(dead_code)",
        "cfg_attr(test, allow(dead_code))",
        "expect(dead_code)",
    ] {
        tree.write(
            "src/probe.rs",
            &format!("{}[{attribute}]\nfn probe() {{}}\n", '#'),
        );
        tree.rejects(if attribute.starts_with("expect") {
            "attribute without reason"
        } else {
            "an allow( lint attribute"
        });
    }
}

#[test]
fn baseline_counts_every_lint_and_marker() {
    // Given two expected lints and suppression markers, when checked, then R4 requires exact counts.
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = LintTree::new();
    tree.write(
        "src/probe.rs",
        &format!(
            "{}[expect(dead_code, unused_imports, reason = \"probe\")]\nfn probe() {{}}\n",
            '#'
        ),
    );
    tree.rejects("src/probe.rs: 2 lint exceptions, baseline.txt says 0");
    tree.write(
        "src/probe.c",
        &format!(
            "// {0}LINT\n// {0}LINTNEXTLINE\n// cppcheck-{1} unusedFunction\n",
            "NO", "suppress"
        ),
    );
    tree.write("src/probe.go", &format!("//{}:unused // probe\n", "nolint"));
    tree.write(
        "tools/lint/baseline.txt",
        "src/lib.rs 1\nsrc/probe.rs 2\nsrc/probe.c 3\nsrc/probe.go 1\n",
    );
    let output = tree.check();
    assert!(output.status.success(), "{output:?}");
    tree.write(
        "tools/lint/baseline.txt",
        "src/lib.rs 1\nsrc/probe.rs 1\nsrc/probe.c 3\nsrc/probe.go 1\n",
    );
    tree.rejects("src/probe.rs: 2 lint exceptions, baseline.txt says 1");
}

#[test]
#[cfg(unix)]
fn absent_javascript_needs_no_syntax_check() {
    // Given no JavaScript files, when the shared lint function runs, then no syntax check runs.
    if !tool_present("bash", "--version") {
        return;
    }
    let tree = LintTree::new();
    let output = javascript_step(&tree, "");
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(text.is_empty(), "{text}");
}

#[cfg(unix)]
fn javascript_step(tree: &LintTree, setup: &str) -> Output {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script = fs::read_to_string(root.join("tools/lint.sh")).expect("read language lint script");
    let (_, rest) = script
        .split_once("lint_wasm() {\n")
        .expect("wasm lint function");
    let (step, _) = rest.split_once("\n}\n").expect("end of wasm lint function");
    // Isolate syntax checking from repository enumeration and TypeScript checking.
    let setup = format!(
        "{setup}\nfiles() {{ find \"$1\" -type f \\( -name '*.js' -o -name '*.mjs' \\) 2>/dev/null || true; }}\ntsc() {{ :; }}\ntype_check() {{ :; }}\nlint_wasm() {{\n{step}\n}}"
    );
    Command::new("bash")
        .args(["-euo", "pipefail", "-c", &format!("{setup}\nlint_wasm")])
        .current_dir(&tree.0)
        .output()
        .expect("run JavaScript lint step")
}

#[test]
#[cfg(unix)]
fn missing_node_fails_the_step() {
    // Given JavaScript files and no Node, when the step runs, then it fails and prints no SKIPPED.
    if !tool_present("bash", "--version") {
        return;
    }
    let tree = LintTree::new();
    tree.write("tools/probe.js", "const value = 1;\n");
    let output = javascript_step(
        &tree,
        "node() { echo 'node: command not found' >&2; return 127; }",
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(!text.contains("SKIPPED"), "{text}");
}

#[test]
#[cfg(unix)]
fn javascript_syntax_failure_stops_the_gate() {
    // Given a failing Node syntax check, when the step runs, then its failure stops the gate.
    if !tool_present("bash", "--version") {
        return;
    }
    let tree = LintTree::new();
    tree.write("tools/probe.js", "const = ;\n");
    let output = javascript_step(&tree, "node() { echo \"$*\"; return 23; }");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(text.contains("--check tools/probe.js"), "{text}");
}
