//! Linux only: the built shared library has its short SONAME, and a program linked with its full path
//! records only the short name.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

fn target_profile_dir() -> PathBuf {
    // The test binary is target/<profile>/deps/<name>; go up two levels.
    let exe = std::env::current_exe().expect("test executable path");
    exe.parent()
        .and_then(|p| p.parent())
        .expect("target profile directory")
        .to_path_buf()
}

fn readelf_dynamic(path: &PathBuf) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf -d failed on {}", path.display());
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
    let lib = target_profile_dir().join("libricemath_expmath_capi.so");
    assert!(lib.exists(), "missing {}", lib.display());
    let dynamic = readelf_dynamic(&lib);
    assert!(
        dynamic.contains("Library soname: [libricemath_expmath_capi.so]"),
        "unexpected SONAME in:\n{dynamic}"
    );
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = target_profile_dir().join("libricemath_expmath_capi.so");
    assert!(lib.exists(), "missing {}", lib.display());
    let dir = std::env::temp_dir().join(format!("soname-link-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let src = dir.join("main.c");
    let exe = dir.join("main");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    let status = Command::new("cc")
        .arg(&src)
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .arg("-Wl,-rpath-link,".to_owned() + &lib.parent().unwrap().display().to_string())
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
