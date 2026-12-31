//! Given isolated repositories, language lint selection and failures are observable.
#![cfg(unix)]

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Repo(PathBuf);

impl Repo {
    fn new() -> Option<Self> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        if !root.join("tools").is_dir() {
            eprintln!("language lint: tools/ is absent from this package");
            return None;
        }
        assert!(
            root.join("tools/lint.sh").is_file(),
            "tools/lint.sh is missing"
        );
        let repo = Self(std::env::temp_dir().join(format!(
            "expmath-language-lint-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        for folder in ["tools", "wasm", "cobol", "bin", "home"] {
            fs::create_dir_all(repo.0.join(folder)).unwrap();
        }
        fs::copy(root.join("tools/lint.sh"), repo.0.join("tools/lint.sh")).unwrap();
        fs::write(repo.0.join("wasm/test.js"), "// syntax test\n").unwrap();
        fs::write(repo.0.join("cobol/test.cob"), "test\n").unwrap();
        for name in [
            "git", "dirname", "mktemp", "cut", "sort", "grep", "cat", "touch", "find", "sed", "rm",
        ] {
            let out = Command::new("/bin/sh")
                .args(["-c", &format!("command -v {name}")])
                .env("PATH", "/usr/bin:/bin")
                .output()
                .unwrap();
            assert!(out.status.success());
            let path = String::from_utf8(out.stdout).unwrap();
            std::os::unix::fs::symlink(path.trim(), repo.0.join("bin").join(name)).unwrap();
        }
        repo.fake("node", "exit 0");
        repo.fake("cobc", "exit 0");
        for args in [
            vec!["init", "-q"],
            vec!["add", "."],
            vec![
                "-c",
                "user.name=Lint Test",
                "-c",
                "user.email=lint@example.invalid",
                "commit",
                "-qm",
                "seed",
            ],
            vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
        ] {
            let out = repo.command("git").args(args).output().unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        Some(repo)
    }

    fn command(&self, program: &str) -> Command {
        let mut cmd = Command::new(program);
        cmd.current_dir(&self.0)
            .env_clear()
            .env("HOME", self.0.join("home"))
            .env("PATH", self.0.join("bin"))
            .env("LC_ALL", "C.UTF-8")
            .env("GIT_CONFIG_NOSYSTEM", "1");
        cmd
    }

    fn fake(&self, name: &str, body: &str) {
        let path = self.0.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn lint(&self, args: &[&str]) -> Output {
        self.command("/bin/sh")
            .arg("tools/lint.sh")
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn clean_branch_names_no_language() {
    let Some(repo) = Repo::new() else { return };
    let out = repo.lint(&[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn untracked_file_selects_only_its_language() {
    let Some(repo) = Repo::new() else { return };
    fs::write(repo.0.join("wasm/new.js"), "// new\n").unwrap();
    repo.fake("node", "echo checked:$2");
    let out = repo.lint(&[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("lint: wasm is done"), "{text}");
    assert!(!text.contains("cobol"), "{text}");
    // Successful lint output is quiet; force a finding to prove new files are checked too.
    repo.fake("node", "case $2 in *new.js) exit 1;; esac");
    assert_eq!(repo.lint(&[]).status.code(), Some(1));
}

#[test]
fn finding_exits_one_and_names_language() {
    let Some(repo) = Repo::new() else { return };
    repo.fake("node", "echo deliberate-finding; exit 1");
    let out = repo.lint(&["wasm"]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("deliberate-finding"), "{text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some(repo) = Repo::new() else { return };
    fs::remove_file(repo.0.join("bin/node")).unwrap();
    let out = repo.lint(&["wasm"]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("node"), "{text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");
}

#[test]
fn tracked_and_committed_changes_select_their_language() {
    let Some(repo) = Repo::new() else { return };
    fs::write(repo.0.join("cobol/test.cob"), "changed\n").unwrap();
    let out = repo.lint(&[]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "lint: cobol is done\n"
    );
    for args in [
        vec!["add", "cobol/test.cob"],
        vec![
            "-c",
            "user.name=Lint Test",
            "-c",
            "user.email=lint@example.invalid",
            "commit",
            "-qm",
            "change",
        ],
    ] {
        assert!(
            repo.command("git")
                .args(args)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    let out = repo.lint(&[]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "lint: cobol is done\n"
    );
}

#[test]
fn all_runs_each_language_and_keeps_failures() {
    let Some(repo) = Repo::new() else { return };
    repo.fake("node", "exit 1");
    let out = repo.lint(&["--all"]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("lint: wasm has findings"), "{text}");
    assert!(text.contains("lint: cobol is done"), "{text}");
    assert!(!text.contains("lint: cobol has findings"), "{text}");
    let listed = repo.lint(&["--list"]);
    assert!(listed.status.success());
    assert_eq!(String::from_utf8(listed.stdout).unwrap(), "wasm\ncobol\n");
}

#[test]
fn gate_retains_excel_eslint_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("Excel ESLint gate: tools/ is absent from this package");
        return;
    }
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("read gate script");
    assert!(root.join("excel/eslint.config.mjs").is_file());
    assert!(
        gate.lines().any(|line| line
            == "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"),
        "the gate must retain the Excel ESLint invocation"
    );
}
