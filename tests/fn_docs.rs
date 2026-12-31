//! Given/When/Then regression tests for the public-function documentation gate.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

mod tool_present;
use tool_present::tool_present;

static NEXT_CASE: AtomicUsize = AtomicUsize::new(0);

struct SourceTree(PathBuf);

impl SourceTree {
    fn new(source: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target/fn-docs-tests")
            .join(format!(
                "{}-{}",
                std::process::id(),
                NEXT_CASE.fetch_add(1, Ordering::Relaxed)
            ));
        fs::create_dir_all(root.join("src/nested")).expect("create test source directory");
        fs::write(root.join("src/nested/sample.rs"), source).expect("write test source");
        Self(root)
    }

    fn check(&self) -> Output {
        Command::new("python3")
            .arg("-I")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tools/lint/check_fn_docs.py"
            ))
            .arg("--root")
            .arg(&self.0)
            .output()
            .expect("run function documentation checker")
    }
}

impl Drop for SourceTree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("clean test source directory");
    }
}

const SECTIONS: &str = "/// # Usage\n/// Call this function.\n/// # Examples\n/// An example.\n/// # See also\n/// Related functions.\n";

#[test]
fn missing_sections_fail_with_location() {
    // Given an undocumented public function, when checked, then every missing section is reported.
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = SourceTree::new("pub fn missing() {}\n");
    let output = tree.check();
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stdout).expect("UTF-8 diagnostics");
    assert!(message.contains("src/nested/sample.rs:1:"), "{message}");
    for heading in ["# Usage", "# Examples", "# See also"] {
        assert!(message.contains(heading), "{message}");
    }
}

#[test]
fn each_required_section_is_checked_independently() {
    // Given one missing section, when checked, then only that section is reported.
    if !tool_present("python3", "--version") {
        return;
    }
    for heading in ["# Usage", "# Examples", "# See also", "# Errors"] {
        let docs = format!("{SECTIONS}/// # Errors\n/// Invalid input.\n")
            .replace(&format!("/// {heading}\n"), "");
        let tree = SourceTree::new(&format!("{docs}pub fn sample() -> Result<(), E> {{}}"));
        let output = tree.check();
        assert_eq!(output.status.code(), Some(1));
        let message = String::from_utf8(output.stdout).expect("UTF-8 diagnostics");
        assert!(message.contains(&format!("missing {heading}")), "{message}");
    }
}

#[test]
fn documented_functions_and_attributes_pass() {
    // Given complete docs and attributes, when checked, then no Errors is needed for plain values.
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = SourceTree::new(&format!(
        "{SECTIONS}#[must_use]\n#[cfg(feature = \"std\")]\npub const fn sample() -> u32 {{ 0 }}"
    ));
    let output = tree.check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn qualified_multiline_result_requires_errors() {
    // Given a multiline qualified Result return, when checked, then Errors is required.
    if !tool_present("python3", "--version") {
        return;
    }
    let signature = "pub fn sample<T>(\n x: T,\n) -> core::result::Result<T, E>\nwhere T: Copy\n{}";
    let tree = SourceTree::new(&format!("{SECTIONS}{signature}"));
    let output = tree.check();
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stdout).expect("UTF-8 diagnostics");
    assert!(message.contains("missing # Errors"), "{message}");
    let complete = SourceTree::new(&format!(
        "{SECTIONS}/// # Errors\n/// Invalid.\n{signature}"
    ));
    assert!(complete.check().status.success());
}

#[test]
fn comments_strings_and_restricted_functions_are_ignored() {
    // Given non-public items and quoted declarations, when checked, then they create no findings.
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = SourceTree::new(
        r####"
//! pub fn module_example() {}
// pub fn commented() {}
/* outer /* nested */ pub fn block_comment() {} */
const TEXT: &str = "pub fn quoted() {}";
const RAW: &str = r###"pub fn raw() {}"###;
fn private() -> Result<(), E> {}
pub(crate) fn internal() {}
pub(super) fn parent() {}
"####,
    );
    assert!(tree.check().status.success());
}

#[test]
fn example_headings_and_previous_item_docs_do_not_count() {
    // Given headings inside an example or on another item, when checked, then docs are missing.
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = SourceTree::new(&format!(
        "{SECTIONS}pub struct Previous;\n/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn sample() {{}}"
    ));
    let output = tree.check();
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stdout).expect("UTF-8 diagnostics");
    for heading in ["# Usage", "# Examples", "# See also"] {
        assert!(message.contains(heading), "{message}");
    }
}

#[test]
fn generated_forms_inherit_docs_but_handwritten_forms_need_sections() {
    // Given generated and handwritten forms, when checked, then only generated documentation is inherited.
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools")
        .is_dir()
    {
        eprintln!("tools/ is absent from the unpacked crate; skipping documentation checker");
        return;
    }
    if !tool_present("python3", "--version") {
        return;
    }
    let tree = SourceTree::new("pub fn handwritten_ratio() {}\n");
    fs::create_dir_all(tree.0.join("src/generated")).expect("create generated folder");
    fs::write(
        tree.0.join("src/generated/sample.rs"),
        "pub fn sample_ratio() {}\n",
    )
    .expect("write generated form");
    let output = tree.check();
    assert!(!output.status.success());
    let message = String::from_utf8(output.stdout).expect("UTF-8 diagnostics");
    assert!(message.contains("src/nested/sample.rs:1:"), "{message}");
    assert!(!message.contains("src/generated/"), "{message}");
    fs::write(tree.0.join("src/nested/sample.rs"), "").expect("remove handwritten declaration");
    assert!(tree.check().status.success());
}
