//! Given/When/Then checks of the release workflows in `.github/workflows/`.
//! The unpacked crate file has no `.github/`: then each test prints a message and passes.

use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

type Res = Result<(), Box<dyn Error>>;

fn fail(message: String) -> Box<dyn Error> {
    message.into()
}

fn workflows_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows")
}

fn read_workflows() -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let dir = workflows_dir();
    if !dir.is_dir() {
        println!("no .github/workflows folder here (crate file): test skipped");
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "yml") {
            let name = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            out.push((name, std::fs::read_to_string(&path)?));
        }
    }
    out.sort();
    Ok(out)
}

/// Names `LIB_*` that the text uses but does not define under an `env:` key.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut defined = Vec::new();
    let mut used = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        let mut rest = line;
        while let Some(pos) = rest.find("LIB_") {
            let tail = &rest[pos..];
            let len = tail
                .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .unwrap_or(tail.len());
            let name = &tail[..len];
            let is_definition = trimmed.starts_with(name) && trimmed[name.len()..].starts_with(':');
            if is_definition {
                defined.push(name.to_string());
            } else {
                used.push(name.to_string());
            }
            rest = &tail[len..];
        }
    }
    let mut missing: Vec<String> = used.into_iter().filter(|n| !defined.contains(n)).collect();
    missing.sort();
    missing.dedup();
    missing
}

/// Splits a workflow into (job name, job text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.is_empty() {
            in_jobs = line.starts_with("jobs:");
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

fn starts_command(line: &str, program: &str) -> bool {
    let t = line.trim_start().trim_start_matches("- ").trim_start();
    let t = t.strip_prefix("run: ").unwrap_or(t);
    t.starts_with(&format!("{program} "))
}

/// Problems of one job: program used before the step that installs it.
fn job_problems(job: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let lines: Vec<&str> = job.lines().filter(|l| !is_comment(l)).collect();
    let first = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|l| pred(l));
    if let Some(call) = first(&|l| starts_command(l, "cpanm")) {
        let install = first(&|l| l.contains("apt-get install") && l.contains("cpanminus"));
        let perl5lib = first(&|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
        if install.is_none_or(|i| i > call) {
            problems.push("cpanm is called before a step installs it".to_string());
        }
        if perl5lib.is_none_or(|i| i > call) {
            problems.push("cpanm is called before PERL5LIB is put in GITHUB_ENV".to_string());
        }
    }
    if let Some(call) = first(&|l| l.contains("-m pytest") || starts_command(l, "pytest")) {
        let install = first(&|l| l.contains("pip install") && l.contains("pytest"));
        if install.is_none_or(|i| i > call) {
            problems.push("pytest is called before a step installs it".to_string());
        }
    }
    let java_call = first(&|l| {
        starts_command(l, "javac")
            || starts_command(l, "java")
            || starts_command(l, "mvn")
            || l.contains(" java --")
            || l.contains(" java -cp")
    });
    if let Some(call) = java_call {
        let setup = first(&|l| l.contains("actions/setup-java@"));
        if setup.is_none_or(|i| i > call) {
            problems.push("java, javac or mvn is used before the setup-java step".to_string());
        }
    }
    problems
}

fn all_problems(files: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    for (name, text) in files {
        for lib in undefined_lib_names(text) {
            out.push(format!("{name}: {lib} is used and not defined"));
        }
        for (job, body) in jobs(text) {
            for p in job_problems(&body) {
                out.push(format!("{name}: job {job}: {p}"));
            }
        }
        if name == "maven.yml"
            && text
                .lines()
                .any(|l| !is_comment(l) && l.contains("JAVA_HOME_"))
        {
            out.push("maven.yml: names JAVA_HOME_* instead of the setup-java step".to_string());
        }
    }
    out
}

#[test]
fn every_lib_name_is_defined_and_every_program_is_installed() -> Res {
    let files = read_workflows()?;
    let problems = all_problems(&files);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(fail(problems.join("\n")))
    }
}

#[test]
fn an_undefined_lib_name_fails_and_is_named() {
    let text = "env:\n  LIB_A: 1\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

#[test]
fn a_missing_install_step_is_found() {
    let job = "    steps:\n      - run: cpanm --notest X\n      - run: javac a.java\n      - run: python -m pytest\n";
    assert_eq!(job_problems(job).len(), 4);
}

#[cfg(unix)]
#[test]
fn the_cpan_tag_step_accepts_matching_tags_only() -> Res {
    use std::os::unix::fs::PermissionsExt;
    let files = read_workflows()?;
    let Some((_, text)) = files.iter().find(|(n, _)| n == "cpan.yml") else {
        return Ok(());
    };
    let (_, publish) = jobs(text)
        .into_iter()
        .find(|(n, _)| n == "publish")
        .ok_or_else(|| fail("cpan.yml has no publish job".into()))?;
    let at = publish
        .find("- name: Tag version matches")
        .ok_or_else(|| fail("tag step not found".into()))?;
    let step = &publish[at..];
    let run_at = step
        .find("run: |\n")
        .ok_or_else(|| fail("no run text".into()))?
        + "run: |\n".len();
    let mut script = String::new();
    for line in step[run_at..].lines() {
        if !line.starts_with("          ") {
            break;
        }
        script.push_str(&line[10..]);
        script.push('\n');
    }
    let tmp = std::env::temp_dir().join(format!("cpan-tag-step-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("perl"))?;
    std::fs::create_dir_all(tmp.join("bin"))?;
    std::fs::write(tmp.join("perl/Math-RiceMath-Expmath-v0.2.0.tar.gz"), b"")?;
    let curl = tmp.join("bin/curl");
    std::fs::write(&curl, "#!/bin/sh\nprintf 404\n")?;
    std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755))?;
    let path = format!(
        "{}:{}",
        tmp.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut result = Ok(());
    for (tag, ok) in [("v0.2.0", true), ("perl-v0.2.0", true), ("v0.2.1", false)] {
        let status = Command::new("bash")
            .arg("-c")
            .arg(&script)
            .current_dir(&tmp)
            .env("PATH", &path)
            .env("TAG", tag)
            .env("GITHUB_ENV", tmp.join("env"))
            .output()?
            .status;
        if status.success() != ok {
            result = Err(fail(format!(
                "tag {tag}: success is {}, want {ok}",
                status.success()
            )));
            break;
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    result
}
