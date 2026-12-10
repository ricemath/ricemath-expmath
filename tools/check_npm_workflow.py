"""Check .github/workflows/npm.yml: publish only from a tag, in environment npm.

Standard library only. The file is read line by line (no YAML parser). The rules:
  1. every `npm publish` without --dry-run is in a job with `environment: npm`;
  2. its job or step `if:` requires github.ref_type == 'tag' and a tag npm-v*,
     and does not allow workflow_dispatch;
  3. every tag pattern is npm-v*;
  4. the file compares the tag with npm-v + the version of wasm/js/package.json;
  5. every action is pinned by a 40-character lowercase commit sha.

Usage:
  python3 -I tools/check_npm_workflow.py FILE   check FILE; exit 1 and print file:line
  python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys
import tempfile

CHECKOUT_SHA = "11bd71901bbe5b1630ceea73d27597364c9af683"
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
STEP_START = "      - "
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
PUBLISH = "npm publish"
TAG_GUARD = "github.ref_type == 'tag'"
PATTERN_GUARD = "startsWith(github.ref_name, 'npm-v')"
TAGS = re.compile(r"^\s*tags:")
VERSION_CHECK = re.compile(r'"\$TAG"\s*!=\s*"npm-v\$version"')


def _spans(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (name, first line index, end index) of every job under `jobs:`."""
    starts: list[tuple[str, int]] = []
    in_jobs = False
    for index, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
        elif in_jobs:
            match = JOB.match(line)
            if match:
                starts.append((match.group(1), index))
    spans: list[tuple[str, int, int]] = []
    for position, (name, start) in enumerate(starts):
        end = starts[position + 1][1] if position + 1 < len(starts) else len(lines)
        spans.append((name, start, end))
    return spans


def _if_values(lines: list[str], start: int, end: int, indent: int) -> str:
    """Return the text of every `if:` key at the given indent in lines[start:end]."""
    prefix = " " * indent + "if:"
    return " ".join(
        line[len(prefix):].strip() for line in lines[start:end] if line.startswith(prefix)
    )


def _check_publish(name: str, lines: list[str], spans: list[tuple[str, int, int]],
                   index: int) -> list[str]:
    """Return the errors of one `npm publish` line that has no --dry-run."""
    number = index + 1
    job = [span for span in spans if span[1] <= index < span[2]]
    if not job:
        return [f"{name}:{number}: npm publish is outside any job"]
    _, start, end = job[0]
    step = start
    for back in range(index, start, -1):
        if lines[back].startswith(STEP_START):
            step = back
            break
    step_end = end
    for forward in range(index + 1, end):
        if lines[forward].startswith(STEP_START):
            step_end = forward
            break
    condition = _if_values(lines, start, end, 4) + " " + _if_values(lines, step, step_end, 8)
    errors: list[str] = []
    if "workflow_dispatch" in condition or TAG_GUARD not in condition:
        errors.append(
            f"{name}:{number}: npm publish without --dry-run can run on workflow_dispatch; "
            "its if: must require github.ref_type == 'tag'"
        )
    if PATTERN_GUARD not in condition:
        errors.append(
            f"{name}:{number}: tag pattern is not npm-v*; "
            "its if: must require startsWith(github.ref_name, 'npm-v')"
        )
    has_env = any(
        line.startswith("    environment:") and line.strip() == "environment: npm"
        for line in lines[start:end]
    )
    if not has_env:
        errors.append(f"{name}:{number}: the publish job has no environment: npm")
    return errors


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings for the text of one workflow file."""
    errors: list[str] = []
    lines = text.splitlines()
    spans = _spans(lines)
    for index, line in enumerate(lines):
        number = index + 1
        match = USES.match(line)
        if match:
            action = match.group(1)
            if not action.startswith("./") and "@" in action:
                ref = action.split("@", 1)[1]
                if not FULL_SHA.match(ref):
                    errors.append(
                        f"{name}:{number}: action {action} is not pinned by a 40-character sha"
                    )
        if TAGS.match(line) and "npm-v*" not in line:
            errors.append(f"{name}:{number}: tag pattern is not npm-v*")
        if PUBLISH in line and "--dry-run" not in line:
            errors.extend(_check_publish(name, lines, spans, index))
    if not any(TAGS.match(line) for line in lines):
        errors.append(f"{name}:1: no tag trigger; the tag pattern must be npm-v*")
    if "wasm/js/package.json" not in text or not VERSION_CHECK.search(text):
        errors.append(
            f"{name}:1: tag/version check is missing: the tag must equal npm-v plus "
            "the version of wasm/js/package.json"
        )
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@CHECKOUT_SHA # v4.2.2
      - name: Tag matches the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version="$(node -p "require('./wasm/js/package.json').version")"
          if [ "$TAG" != "npm-v$version" ]; then
            exit 1
          fi
      - name: Dry run of the publish (manual run only)
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def _variant(old: str, new: str) -> str:
    """Return GOOD with one replacement (the failure under test)."""
    good = GOOD.replace("CHECKOUT_SHA", CHECKOUT_SHA)
    if old not in good:
        missing = "self-test text not found: " + repr(old)
        raise ValueError(missing)
    return good.replace(old, new)


def self_test() -> int:
    """Check each failure with its message, and one good file that passes."""
    cases: list[tuple[str, str, str | None]] = [
        ("good file", GOOD.replace("CHECKOUT_SHA", CHECKOUT_SHA), None),
        (
            "publish on dispatch",
            _variant(
                "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
                "    if: github.event_name == 'workflow_dispatch' || github.ref_type == 'tag'",
            ),
            "can run on workflow_dispatch",
        ),
        ("no environment", _variant("    environment: npm\n", ""), "no environment: npm"),
        ("tag pattern", _variant("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern is not npm-v*"),
        (
            "no version check",
            _variant('if [ "$TAG" != "npm-v$version" ]; then', 'if [ -n "$TAG" ]; then'),
            "tag/version check is missing",
        ),
        (
            "unpinned action",
            _variant(f"actions/checkout@{CHECKOUT_SHA}", "actions/checkout@v4"),
            "not pinned by a 40-character sha",
        ),
    ]
    failures: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        for label, body, expected in cases:
            path = pathlib.Path(tmp) / ("case-" + label.replace(" ", "-") + ".yml")
            path.write_text(body, encoding="utf-8")
            errors = check_text(path.name, path.read_text(encoding="utf-8"))
            if expected is None:
                if errors:
                    failures.append(f"{label}: expected pass, got {errors!r}")
            elif not any(expected in error for error in errors):
                failures.append(f"{label}: expected {expected!r}, got {errors!r}")
    for failure in failures:
        print("check_npm_workflow: self-test: " + failure, file=sys.stderr)
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    """Check the file named in argv, or run the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = pathlib.Path(argv[1])
    errors = check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print("check_npm_workflow: " + error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
