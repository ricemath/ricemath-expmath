//! Given/When/Then: the Blood workspace under `blood/` keeps its manifest, source and record rules.
//!
//! The tests read files only. They start no program. When `blood/` is not in the package (a
//! published crate), each test passes with a message.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("blood")
}

fn read(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "blood") {
            out.push(path);
        }
    }
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn native_workspace_manifests() {
    // Given the new workspace, when its manifests are read, then names, pin and caps are as specified.
    let Some(ws) = read(&root().join("workspace.blood")) else {
        eprintln!("blood_package skipped: blood/ is not in this package");
        return;
    };
    assert_eq!(
        squash(&ws),
        r#"Workspace { members: ["expmath", "check"], toolchain: "0.0.25" }"#
    );
    let lib = read(&root().join("expmath/package.blood")).expect("expmath manifest");
    assert_eq!(
        squash(&lib),
        r#"Package { name: "ricemath_expmath", version: "0.1.2", caps: [] }"#
    );
    let check = squash(&read(&root().join("check/package.blood")).expect("check manifest"));
    assert!(check.contains(r#"entry: "check.main""#), "{check}");
    assert!(
        check.contains(r#"deps: [Dep { name: "ricemath_expmath" }]"#),
        "{check}"
    );
    assert!(check.contains("caps: [.Env, .Fs, .Stdio]"), "{check}");
    assert!(!check.contains("ffi"), "{check}");
    let cargo =
        read(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).expect("Cargo.toml");
    assert!(cargo.contains("version = \"0.1.2\""));
}

#[test]
fn native_sources_restrictions() {
    // Given the Blood sources, when scanned, then there is no foreign linkage, no forbidden
    // standard math call and no system access in non-test library code.
    let mut files = Vec::new();
    sources(&root(), &mut files);
    if files.is_empty() {
        eprintln!("blood_package skipped: no Blood source in this package");
        return;
    }
    let forbidden = [
        "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin", "cos", "sin_cos",
        "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "cbrt", "hypot", "erf",
        "erfc",
    ];
    for file in &files {
        let text = read(file).expect("source");
        let name = file.display().to_string();
        assert!(!text.contains("extern"), "{name}: extern");
        let manifest = name.ends_with("package.blood") || name.ends_with("workspace.blood");
        let library = !manifest
            && file.starts_with(root().join("expmath"))
            && !name.ends_with("_tests.blood");
        if library {
            assert!(
                text.starts_with("namespace ricemath_expmath"),
                "{name}: namespace"
            );
            assert!(!text.contains("std.sys."), "{name}: std.sys.");
            for f in forbidden {
                for call in [
                    format!("std.f64.{f}("),
                    format!("std.f32.{f}("),
                    format!(".{f}("),
                ] {
                    assert!(!text.contains(&call), "{name}: {call}");
                }
            }
        }
    }
    for pkg in ["expmath", "check"] {
        let text = read(&root().join(pkg).join("package.blood")).expect("manifest");
        assert!(!text.contains("ffi"), "{pkg}: ffi");
    }
}

#[test]
fn batch_port_has_tests_and_public_functions() {
    // Given src/batch.rs, when its port is read, then each public function and f32 twin exists
    // with a unit test.
    let Some(text) = read(&root().join("expmath/batch.blood")) else {
        eprintln!("blood_package skipped: blood/ is not in this package");
        return;
    };
    let tests = read(&root().join("expmath/batch_tests.blood")).expect("batch tests");
    for f in [
        "batch_kernel",
        "pade_eval_batch",
        "series_reciprocal_batch",
        "pade_eval_batch_f32",
        "series_reciprocal_batch_f32",
    ] {
        assert!(text.contains(&format!("pub fn {f}(")), "{f}");
        assert!(tests.contains(&format!("{f}(")), "{f} untested");
    }
    for reason in [
        "must not be empty",
        "must be finite",
        "zero or undefined denominator",
        "nonfinite quotient",
        "length must be in 1..=32",
        "too few coefficients",
        "constant outside the series domain",
        "nonfinite series coefficient",
    ] {
        assert!(text.contains(reason), "{reason}");
        assert!(tests.contains(reason), "{reason} untested");
    }
}

#[test]
fn compiler_fault_record_structure() {
    // Given blood/COMPILER-BUGS.md, when read, then title, purpose lines and parts list are there
    // and the user-page marker is not.
    let Some(text) = read(&root().join("COMPILER-BUGS.md")) else {
        eprintln!("blood_package skipped: blood/ is not in this package");
        return;
    };
    assert!(text.starts_with("# "));
    assert!(!text.contains("<!-- user-page -->"));
    for part in [
        "reproducer",
        "package.blood",
        "Exact commands",
        "blood --version",
        "architecture",
        "Expected output",
        "Actual output",
        "Workaround",
        "sizes tried",
    ] {
        assert!(text.contains(part), "{part}");
    }
}
