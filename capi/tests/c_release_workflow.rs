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

#[test]
fn matrix_has_ten_entries_with_levels_and_no_fma() {
    let w = read(".github/workflows/c-release.yml");
    let build = w.split("\n  release:").next().unwrap();
    let matrix = build.split("        include:\n").nth(1).unwrap();
    let matrix = matrix.split("    runs-on:").next().unwrap();
    let entries: Vec<&str> = matrix.split("          - target: ").skip(1).collect();
    assert_eq!(entries.len(), 10);
    let count = |t: &str, l: &str| {
        entries
            .iter()
            .filter(|e| e.starts_with(t) && e.contains(&format!("level: {l}\n")))
            .count()
    };
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.contains("level: baseline\n"))
            .count(),
        6
    );
    assert_eq!(count("aarch64-pc-windows-msvc", "baseline"), 1);
    assert!(w.contains("os: windows-11-arm"));
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for l in ["x86-64-v3", "x86-64-v4"] {
            assert_eq!(count(t, l), 1, "{t} {l}");
        }
    }
    assert!(w.contains("RUSTFLAGS:"));
    assert!(w.contains("-C target-cpu={0} -C target-feature=-fma"));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(w.contains("RICEMATH_EXPMATH_LIB") && w.contains("RICEMATH_EXPMATH_RESULTS"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(w.contains("archives=(*.tar.gz *.zip)"));
}

#[test]
fn docs_list_archives_with_normal_one_first() {
    let d = read("docs/c-api.md");
    let normal = d
        .find("| `ricemath-expmath-capi-<version>-<target>`")
        .expect("normal row");
    let v3 = d.find("-<target>-x86-64-v3").expect("v3 row");
    assert!(normal < v3);
    assert!(d.contains("aarch64-pc-windows-msvc"));
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
