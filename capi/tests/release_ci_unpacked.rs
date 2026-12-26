//! Repository test: release-ci.yml tests the unpacked crate package in each of its three jobs.

use std::fs;

fn job<'a>(workflow: &'a str, name: &str) -> &'a str {
    let start = workflow
        .find(&format!("\n  {name}:\n"))
        .unwrap_or_else(|| panic!("no job {name}"));
    let rest = &workflow[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .find(|(i, _)| {
            let tail = &rest[i + 3..];
            !tail.starts_with(' ')
                && !tail.starts_with('\n')
                && *i > 0
                && tail.contains(":\n")
                && tail
                    .lines()
                    .next()
                    .is_some_and(|l| !l.starts_with(' ') && l.ends_with(':'))
        })
        .map_or(rest.len(), |(i, _)| i);
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    // Given release-ci.yml, when the jobs are read, then native, musl and emulated test the .crate file.
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    let workflow = fs::read_to_string(path).expect("read release-ci.yml");
    for name in ["native", "musl", "emulated"] {
        let text = job(&workflow, name);
        assert!(
            text.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(text.contains("tar -xzf"), "{name}");
        assert!(text.contains("unpacked"), "{name}");
    }
    for name in ["native", "musl"] {
        let text = job(&workflow, name);
        assert!(text.contains("expected exactly one .crate file"), "{name}");
    }
    assert!(job(&workflow, "native").contains("cygpath -u"));
    let emulated = job(&workflow, "emulated");
    assert!(emulated.contains("cross test --release --target"));
    assert!(emulated.contains("CROSS_CONFIG"));
    let cross = fs::read_to_string(format!(
        "{}/../.github/cross.toml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("read cross.toml");
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = cross
            .split("[target.")
            .find(|t| t.starts_with(target))
            .expect(target);
        assert!(table.contains("runner = \"native\""), "{target}");
    }
}
