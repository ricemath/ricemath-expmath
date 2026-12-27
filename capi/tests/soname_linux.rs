//! Linux only: the built shared library has its short SONAME, and a program linked with its full path
//! records only the short name.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

fn built_shared_library() -> PathBuf {
    // Build the cdylib of this package and take its path from cargo's JSON messages.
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
        .expect("cargo build runs");
    assert!(out.status.success(), "cargo build of the library failed");
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines().filter(|l| l.contains("\"cdylib\"")) {
        if let Some(start) = line.find("\"filenames\":[") {
            for part in line[start..].split('"') {
                if part.ends_with(".so") && part.contains("libricemath_expmath_capi") {
                    return PathBuf::from(part);
                }
            }
        }
    }
    panic!("cargo did not report the shared library");
}

fn readelf_dynamic(path: &PathBuf) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        path.display()
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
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
    assert!(lib.exists(), "missing {}", lib.display());
    let dynamic = readelf_dynamic(&lib);
    assert!(
        dynamic.contains("Library soname: [libricemath_expmath_capi.so]"),
        "unexpected SONAME in:\n{dynamic}"
    );
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = built_shared_library();
    assert!(lib.exists(), "missing {}", lib.display());
    let dir = std::env::temp_dir().join(format!("soname-link-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let src = dir.join("main.c");
    let exe = dir.join("main");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    let status = Command::new("cc")
        .arg(&src)
        // The program uses no symbol of the library, so keep it in NEEDED.
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("cc runs");
    assert!(status.success(), "linking by full path failed");
    let needed = needed_entries(&readelf_dynamic(&exe));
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
