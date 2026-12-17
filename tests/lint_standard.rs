//! Given/When/Then regression tests for lint standard v1 enforcement.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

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
    let output = LintTree::new().check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn weakened_workspace_and_package_lints_fail() {
    // Given weakened workspace or local package lints, when checked, then R1 rejects them.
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
fn absent_javascript_has_a_skip_reason() {
    // Given no JavaScript files, when the gate lint step runs, then it explains the skip.
    let tree = LintTree::new();
    let output = javascript_step(&tree, "");
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(text.contains("SKIPPED: no JavaScript files"), "{text}");
}

fn javascript_step(tree: &LintTree, setup: &str) -> Output {
    let gate = include_str!("../tools/gate.sh");
    let (_, rest) = gate
        .split_once("step \"JavaScript lint v1\"\n")
        .expect("JavaScript step");
    // The step ends at the next `step "` header; the Python steps may be inserted after it.
    let (step, _) = rest.split_once("\nstep \"").expect("next gate step");
    Command::new("bash")
        .args(["-euo", "pipefail", "-c", &format!("{setup}\n{step}")])
        .current_dir(&tree.0)
        .output()
        .expect("run JavaScript lint step")
}

#[test]
fn missing_node_fails_the_step() {
    // Given JavaScript files and no Node, when the step runs, then it fails and prints no SKIPPED.
    let tree = LintTree::new();
    tree.write("tools/probe.js", "const value = 1;\n");
    let output = javascript_step(
        &tree,
        "node() { echo 'node: command not found' >&2; return 127; }",
    );
    assert_eq!(output.status.code(), Some(127), "{output:?}");
    let text = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(!text.contains("SKIPPED"), "{text}");
}

#[test]
fn javascript_syntax_failure_stops_the_gate() {
    // Given a failing Node syntax check, when the step runs, then its failure stops the gate.
    let tree = LintTree::new();
    tree.write("tools/probe.js", "const = ;\n");
    let output = javascript_step(&tree, "node() { echo \"$*\"; return 23; }");
    assert_eq!(output.status.code(), Some(23), "{output:?}");
    let text = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(text.contains("--check tools/probe.js"), "{text}");
}

#[test]
fn live_baseline_exceptions_have_specific_reasons() {
    // Given the repository, when the lint checker runs, then it passes and every
    // listed exception has a specific reason at its site.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py"])
        .current_dir(&root)
        .output()
        .expect("run lint checker");
    assert!(output.status.success(), "{output:?}");
    let report = String::from_utf8(output.stdout).expect("UTF-8 report");
    let baseline = fs::read_to_string(root.join("tools/lint/baseline.txt")).expect("baseline");
    let mut total = 0;
    for (path, count) in baseline_rows(&baseline) {
        let source = fs::read_to_string(root.join(&path)).expect("exception site");
        let reasons = exception_reasons(&source);
        assert_eq!(reasons.len(), count, "{path}");
        for reason in &reasons {
            assert!(reason_is_specific(reason), "{path}: {reason}");
        }
        total += count;
    }
    let ok = format!("lint standard v1: ok, {total} baseline exceptions");
    assert!(report.contains(&ok), "{report}");
}

fn baseline_rows(text: &str) -> Vec<(String, usize)> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let path = parts.next().expect("baseline path").to_owned();
        let count = parts
            .next()
            .expect("baseline count")
            .parse()
            .expect("baseline number");
        assert!(parts.next().is_none(), "{line}");
        rows.push((path, count));
    }
    rows
}

fn exception_reasons(text: &str) -> Vec<String> {
    let mut reasons = Vec::new();
    for body in attribute_bodies(text) {
        push_expect_reasons(&body, &mut reasons);
    }
    push_markers(text, &mut reasons);
    reasons
}

fn reason_is_specific(reason: &str) -> bool {
    reason.split_whitespace().count() >= 3
        && !reason.to_ascii_lowercase().contains("refactory clears it")
}

fn attribute_bodies(text: &str) -> Vec<String> {
    let mut bodies = Vec::new();
    let mut from = 0;
    while let Some(body) = next_attribute(text, &mut from) {
        bodies.push(body);
    }
    bodies
}

fn next_attribute(text: &str, from: &mut usize) -> Option<String> {
    let bytes = text.as_bytes();
    while bytes.get(*from).is_some() {
        if bytes.get(*from) == Some(&b'#') {
            if let Some(body) = attribute_at(text, from) {
                return Some(body);
            }
        }
        *from += 1;
    }
    None
}

fn attribute_at(text: &str, from: &mut usize) -> Option<String> {
    let bytes = text.as_bytes();
    let mut j = *from + 1;
    if bytes.get(j) == Some(&b'!') {
        j += 1;
    }
    while bytes.get(j).is_some_and(u8::is_ascii_whitespace) {
        j += 1;
    }
    if bytes.get(j) != Some(&b'[') {
        return None;
    }
    j += 1;
    let start = j;
    let mut depth = 1_usize;
    while let Some(byte) = bytes.get(j) {
        if *byte == b'[' {
            if depth >= 2 {
                return None;
            }
            depth += 1;
        } else if *byte == b']' {
            depth -= 1;
            if depth == 0 {
                let body = text.get(start..j)?.to_owned();
                *from = j + 1;
                return Some(body);
            }
        }
        j += 1;
    }
    None
}

fn push_expect_reasons(body: &str, reasons: &mut Vec<String>) {
    let mut from = 0;
    while let Some(inner) = next_expect_inner(body, &mut from) {
        push_expect_reason(inner, reasons);
    }
}

fn next_expect_inner<'a>(body: &'a str, from: &mut usize) -> Option<&'a str> {
    let bytes = body.as_bytes();
    while *from + 6 < bytes.len() {
        let start = *from;
        if word_boundary(bytes, start)
            && body
                .get(start..)
                .is_some_and(|rest| rest.starts_with("expect"))
        {
            let mut j = start + 6;
            while bytes.get(j).is_some_and(u8::is_ascii_whitespace) {
                j += 1;
            }
            if bytes.get(j) == Some(&b'(') {
                *from = j + 1;
                return body.get(j + 1..);
            }
        }
        *from += 1;
    }
    None
}

fn word_boundary(bytes: &[u8], start: usize) -> bool {
    start == 0
        || bytes
            .get(start - 1)
            .is_none_or(|byte| !is_ident_byte(*byte))
}

fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn push_expect_reason(inner: &str, reasons: &mut Vec<String>) {
    if !inner.contains("reason = \"") {
        return;
    }
    let names = inner.split("reason").next().unwrap_or("");
    let Some(reason) = quoted_reason(inner) else {
        return;
    };
    reasons.extend(core::iter::repeat_n(reason, count_lint_names(names)));
}

fn quoted_reason(inner: &str) -> Option<String> {
    let mark = "reason = \"";
    let rest = inner.get(inner.find(mark)? + mark.len()..)?;
    let end = rest.find('"').unwrap_or(rest.len());
    rest.get(..end).map(ToOwned::to_owned)
}

fn count_lint_names(names: &str) -> usize {
    let bytes = names.as_bytes();
    let mut count = 0;
    let mut i = 0;
    while i < bytes.len() {
        if !is_ident_start(bytes.get(i).copied().unwrap_or(0)) {
            i += 1;
            continue;
        }
        i += 1;
        while is_name_continue(bytes, i) {
            i += if bytes.get(i) == Some(&b':') { 2 } else { 1 };
        }
        count += 1;
    }
    count
}

fn is_ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn is_name_continue(bytes: &[u8], index: usize) -> bool {
    if bytes.get(index).is_some_and(|byte| is_ident_byte(*byte)) {
        return true;
    }
    bytes.get(index) == Some(&b':')
        && bytes.get(index + 1) == Some(&b':')
        && bytes
            .get(index + 2)
            .is_some_and(|byte| is_ident_start(*byte))
}

/// Marker spellings are built at run time so this file's text contains none of them.
fn marker_needles() -> [&'static str; 3] {
    [
        concat!("NO", "LINT", "NEXTLINE"),
        concat!("NO", "LINT"),
        concat!("cppcheck-", "suppress"),
    ]
}

fn push_markers(text: &str, reasons: &mut Vec<String>) {
    let needles = marker_needles();
    let tail = concat!("nolint", ":");
    let mut from = 0;
    while let Some((at, len)) = next_marker(text, from, &needles, tail) {
        if len == 0 {
            break;
        }
        let end = at + len;
        let line_end = text
            .get(end..)
            .and_then(|rest| rest.find('\n'))
            .map_or(text.len(), |n| end + n);
        let after = text.get(end..line_end).unwrap_or("");
        reasons.push(marker_reason(after));
        from = end;
    }
}

fn next_marker(text: &str, from: usize, needles: &[&str], tail: &str) -> Option<(usize, usize)> {
    let rest = text.get(from..)?;
    let mut best = None;
    for needle in needles {
        if let Some(pos) = rest.find(needle) {
            best = earlier(best, from + pos, needle.len());
        }
    }
    if let Some((pos, len)) = go_nolint(rest, tail) {
        best = earlier(best, from + pos, len);
    }
    best
}

fn earlier(best: Option<(usize, usize)>, at: usize, len: usize) -> Option<(usize, usize)> {
    match best {
        Some((pos, have)) if pos < at || (pos == at && have >= len) => Some((pos, have)),
        _ => Some((at, len)),
    }
}

fn go_nolint(rest: &str, tail: &str) -> Option<(usize, usize)> {
    let mut offset = 0;
    while offset < rest.len() {
        let Some(pos) = rest.get(offset..).and_then(|part| part.find("//")) else {
            break;
        };
        let at = offset + pos;
        let after = rest.get(at + 2..).unwrap_or("");
        let spaces = after
            .bytes()
            .take_while(|byte| *byte == b' ' || *byte == b'\t')
            .count();
        if after
            .get(spaces..)
            .is_some_and(|spaced| spaced.starts_with(tail))
        {
            return Some((at, 2 + spaces + tail.len()));
        }
        offset = at + 2;
    }
    None
}

fn marker_reason(after: &str) -> String {
    let mut text = after.trim_start();
    if text.starts_with('(') {
        if let Some(end) = text.find(')') {
            text = text.get(end + 1..).unwrap_or("").trim_start();
        }
    }
    let Some(sep) = marker_separator(text) else {
        return String::new();
    };
    let mut tail = text.get(sep..).unwrap_or("").trim_start();
    if tail.starts_with(':') || tail.starts_with(';') {
        tail = tail.get(1..).unwrap_or("").trim_start();
    }
    tail.strip_prefix("//").unwrap_or(tail).trim().to_owned()
}

fn marker_separator(text: &str) -> Option<usize> {
    [text.find(':'), text.find(';'), text.find("//")]
        .into_iter()
        .flatten()
        .min()
}
