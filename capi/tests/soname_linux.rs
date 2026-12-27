//! Linux only: the built shared library has its short SONAME, and a program linked with its full path
//! records only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

/// Builds the cdylib of this package and returns its path, taken from cargo's JSON messages.
fn built_shared_library() -> Option<PathBuf> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-expmath-capi",
            "--lib",
            "--message-format=json",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    for line in text.lines().filter(|l| l.contains("\"cdylib\"")) {
        let Some(start) = line.find("\"filenames\":[") else {
            continue;
        };
        for part in line[start..].split('"') {
            let path = Path::new(part);
            let is_so = path.extension().is_some_and(|e| e == "so");
            if is_so && part.contains("libricemath_expmath_capi") {
                return Some(PathBuf::from(part));
            }
        }
    }
    None
}

/// Runs readelf -d on a file and returns its text, or None when readelf fails.
fn readelf_dynamic(path: &Path) -> Option<String> {
    let out = Command::new("readelf").arg("-d").arg(path).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn needed_entries(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let lib = built_shared_library();
    assert!(lib.is_some(), "cargo did not build the shared library");
    let dynamic = lib.as_deref().and_then(readelf_dynamic).unwrap_or_default();
    assert!(
        dynamic.contains("Library soname: [libricemath_expmath_capi.so]"),
        "unexpected SONAME in:\n{dynamic}"
    );
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = built_shared_library();
    assert!(lib.is_some(), "cargo did not build the shared library");
    let lib = lib.unwrap_or_default();
    let dir = std::env::temp_dir().join(format!("soname-link-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let src = dir.join("main.c");
    let exe = dir.join("main");
    let _ = std::fs::write(&src, "int main(void) { return 0; }\n");
    let status = Command::new("cc")
        .arg(&src)
        // The program uses no symbol of the library, so keep it in NEEDED.
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status();
    assert!(
        status.is_ok_and(|s| s.success()),
        "linking by full path failed"
    );
    let dynamic = readelf_dynamic(&exe).unwrap_or_default();
    let needed = needed_entries(&dynamic);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        needed.iter().any(|n| n == "libricemath_expmath_capi.so"),
        "NEEDED list lacks the short name: {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED list has a path: {needed:?}"
    );
}
