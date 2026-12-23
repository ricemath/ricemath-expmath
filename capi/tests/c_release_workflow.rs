//! Checks the C release workflow file and the matching documentation.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in w.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec.split('@').nth(1).unwrap_or("");
        let sha = sha.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !w.contains(t) {
            return Err(format!("missing target {t}"));
        }
    }
    if !w.contains("SHA256SUMS.txt") {
        return Err("no SHA256SUMS.txt".into());
    }
    let rel = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = rel
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'") {
        return Err("release not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() {
    check_workflow(&read(".github/workflows/c-release.yml")).unwrap();
}

#[test]
fn macos_targets_use_supported_native_runners() {
    let workflow = read(".github/workflows/c-release.yml");
    for (target, runner) in [
        ("x86_64-apple-darwin", "macos-15-intel"),
        ("aarch64-apple-darwin", "macos-15"),
    ] {
        assert!(workflow.contains(&format!("- target: {target}\n            os: {runner}\n")));
    }
}

#[test]
fn workflow_fails_without_push_gate() {
    let w = read(".github/workflows/c-release.yml").replace("github.event_name == 'push'", "true");
    assert!(check_workflow(&w).is_err());
}

#[test]
fn workflow_fails_on_unpinned_action() {
    let w = read(".github/workflows/c-release.yml").replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v4",
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-expmath/releases"));
    assert!(d.contains("ricemath-expmath-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}

#[test]
fn nuget_workflow_publishes_only_from_a_v_tag_with_pinned_actions() {
    let w = read(".github/workflows/nuget.yml");
    assert!(w.contains("tags: ['v*']") && w.contains("workflow_dispatch:"));
    assert!(w.contains("environment: nuget"));
    let publish = w.split("\n  publish:").nth(1).expect("publish job");
    assert!(publish.contains("startsWith(github.ref_name, 'v')"));
    for line in w.lines().filter(|l| l.trim_start().starts_with("- uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        assert!(!spec.starts_with("ricemath/"), "{line}");
        let sha = spec.split('@').nth(1).unwrap_or("");
        let sha = sha.split_whitespace().next().unwrap_or("");
        assert!(
            sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
    }
}
