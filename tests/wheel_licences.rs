//! Given/When/Then tests of the licence files in the wheel jobs of `.github/workflows/wheels.yml`.
//!
//! Given the workflow text, when each step that runs `maturin build` is read, then the step calls
//! `tools/python/stage_licences.sh` before the build; and when each job that builds a wheel is
//! read, then the job calls `tools/python/check_wheel_licences.py` before its upload.

const WHEELS: &str = include_str!("../.github/workflows/wheels.yml");

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";
const BUILD: &str = "maturin build";
const UPLOAD: &str = "upload-artifact";

/// Split the workflow into jobs: a job key is a line with two spaces, a name and a colon.
fn jobs(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    for line in text.lines() {
        let is_job = line.len() > 2
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':')
            && line[2..line.len() - 1]
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some((_, lines)) = out.last_mut() {
            lines.push(line);
        }
    }
    out
}

/// Split a job into steps: a step starts at a line of six spaces and a dash.
fn steps<'a>(job: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut out: Vec<Vec<&str>> = Vec::new();
    for line in job {
        if line.starts_with("      - ") || out.is_empty() {
            out.push(Vec::new());
        }
        out.last_mut().expect("a step").push(line);
    }
    out
}

/// Return the problems of a workflow text; an empty list means the rules hold.
fn problems(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (name, job) in jobs(text) {
        let mut builds = false;
        for step in steps(&job) {
            let Some(build_at) = step.iter().position(|l| l.contains(BUILD)) else {
                continue;
            };
            builds = true;
            let staged = step[..build_at].iter().any(|l| l.contains(STAGE));
            if !staged {
                found.push(format!(
                    "job {name}: a step runs `{BUILD}` with no call of {STAGE} before it"
                ));
            }
        }
        if !builds {
            continue;
        }
        let upload_at = job.iter().position(|l| l.contains(UPLOAD));
        let check_at = job.iter().position(|l| l.contains(CHECK));
        match (check_at, upload_at) {
            (None, _) => found.push(format!(
                "job {name}: builds a wheel with no call of {CHECK}"
            )),
            (Some(c), Some(u)) if c > u => {
                found.push(format!("job {name}: {CHECK} runs after the upload"));
            }
            _ => {}
        }
    }
    found
}

#[test]
fn given_the_workflow_when_each_build_step_is_read_then_it_stages_the_licence_files_first() {
    // Given the committed workflow, when its build steps are read, then each one stages first.
    let found = problems(WHEELS);
    assert!(
        !found.iter().any(|p| p.contains(STAGE)),
        "build steps without the stage call: {found:?}"
    );
}

#[test]
fn given_the_workflow_when_each_wheel_job_is_read_then_it_checks_its_wheels_before_the_upload() {
    // Given the committed workflow, when its wheel jobs are read, then each checks before upload.
    let found = problems(WHEELS);
    assert!(
        !found.iter().any(|p| p.contains(CHECK)),
        "wheel jobs without the check: {found:?}"
    );
}

#[test]
fn given_the_committed_workflow_when_it_is_read_then_no_rule_is_broken() {
    // Given the committed workflow, when all rules are read, then none is broken.
    assert_eq!(problems(WHEELS), Vec::<String>::new());
}

#[test]
fn given_a_copy_without_the_stage_call_when_it_is_read_then_it_is_refused() {
    // Given a copy of the workflow with the stage calls removed, when it is read, then it is refused.
    let changed = WHEELS.replace(&format!("bash {STAGE}"), "true");
    let found = problems(&changed);
    assert!(
        found.iter().any(|p| p.contains(STAGE)),
        "a copy with no stage call must be refused, got {found:?}"
    );
}

#[test]
fn given_a_copy_without_the_check_when_it_is_read_then_it_is_refused() {
    // Given a copy of the workflow with the check calls removed, when it is read, then it is refused.
    let changed = WHEELS.replace(CHECK, "true");
    let found = problems(&changed);
    assert!(
        found.iter().any(|p| p.contains(CHECK)),
        "a copy with no check call must be refused, got {found:?}"
    );
}

#[test]
fn given_a_copy_with_the_check_after_the_upload_when_it_is_read_then_it_is_refused() {
    // Given a copy where the check of the wheels job runs after its upload, when it is read, then it is refused.
    let check_step = "      - name: Check the wheel licence files\n        shell: bash\n        run: $(command -v python3 || command -v python) tools/python/check_wheel_licences.py wheelhouse\n";
    assert!(
        WHEELS.contains(check_step),
        "the check step text must be in the workflow"
    );
    let moved = WHEELS.replacen(check_step, "", 1);
    let upload_end = "          path: wheelhouse/*.whl\n";
    let changed = moved.replacen(upload_end, &format!("{upload_end}{check_step}"), 1);
    let found = problems(&changed);
    assert!(
        found.iter().any(|p| p.contains("after the upload")),
        "a check after the upload must be refused, got {found:?}"
    );
}
