//! Repository test (left out of the crate package): the Python source package is built by
//! `tools/python/build_sdist.sh`, which keeps the licence copies out of python/ while maturin runs.

use core::error::Error;
use std::path::{Path, PathBuf};

fn repository_test_enabled() -> bool {
    std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1")
}

const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

/// Removes the licence copies that a test put into python/ (only the ones it created).
struct CreatedCopies(Vec<PathBuf>);

impl Drop for CreatedCopies {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn fail(message: String) -> Box<dyn Error> {
    message.into()
}

#[test]
fn source_package_builds_with_licence_copies_in_python_and_keeps_them() -> Result<(), Box<dyn Error>>
{
    if !repository_test_enabled() {
        return Ok(());
    }
    // Given licence copies in python/, when the script builds the source package, then it exits 0,
    // the archive holds each licence file once at its root, and the copies are back afterwards.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut created = CreatedCopies(Vec::new());
    for name in LICENCES {
        let target = root.join("python").join(name);
        if target.exists() {
            // A copy left by an interrupted run (SIGKILL skips Drop) is byte-identical to the root
            // file; the test did not create it, so it is kept. Any other file is refused.
            if std::fs::read(&target)? != std::fs::read(root.join(name))? {
                return Err(fail(format!(
                    "{} exists and differs from the root {name}; remove it first",
                    target.display()
                )));
            }
            continue;
        }
        std::fs::copy(root.join(name), &target)?;
        created.0.push(target);
    }

    let out = std::env::temp_dir().join(format!("expmath-sdist-licences-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let status = std::process::Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(&out)
        .current_dir(&root)
        .status()?;
    if !status.success() {
        return Err(fail(format!("build_sdist.sh exited with {status}")));
    }

    for name in LICENCES {
        let back = std::fs::read(root.join("python").join(name))?;
        if back != std::fs::read(root.join(name))? {
            return Err(fail(format!("python/{name} was not put back")));
        }
    }

    let archives: Vec<PathBuf> = std::fs::read_dir(&out)?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.to_string_lossy().ends_with(".tar.gz"))
        .collect();
    if archives.len() != 1 {
        return Err(fail(format!(
            "want one source package in {}, got {}",
            out.display(),
            archives.len()
        )));
    }
    let listing = std::process::Command::new("tar")
        .arg("-tzf")
        .arg(&archives[0])
        .output()?;
    if !listing.status.success() {
        return Err(fail("tar could not list the source package".into()));
    }
    let names = String::from_utf8_lossy(&listing.stdout).into_owned();
    for name in LICENCES {
        let at_root = names
            .lines()
            .filter(|line| line.split_once('/').is_some_and(|(_, rest)| rest == name))
            .count();
        if at_root != 1 {
            return Err(fail(format!(
                "{name} is at the root of the source package {at_root} times, want 1"
            )));
        }
    }

    let _ = std::fs::remove_dir_all(&out);
    Ok(())
}

#[test]
fn no_workflow_job_runs_maturin_sdist_directly() -> Result<(), Box<dyn Error>> {
    if !repository_test_enabled() {
        return Ok(());
    }
    // Given the workflow files, when a step runs maturin with the sdist command, then the step fails;
    // the wheels workflow builds its source package through tools/python/build_sdist.sh.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut saw_script = false;
    for entry in std::fs::read_dir(root.join(".github/workflows"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "yml") {
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        for line in text.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            if words
                .windows(2)
                .any(|pair| pair[0].ends_with("maturin") && pair[1] == "sdist")
            {
                return Err(fail(format!(
                    "{} runs maturin sdist directly: {line}",
                    path.display()
                )));
            }
            if line.contains("build_sdist.sh") {
                saw_script = true;
            }
        }
    }
    if !saw_script {
        return Err(fail(
            "no workflow builds the source package with build_sdist.sh".into(),
        ));
    }
    Ok(())
}
