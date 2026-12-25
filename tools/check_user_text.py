"""Check the text that users read for work-internal words (standard library only).

Run: check_user_text.py [--self-test]. It fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "EXPMATH-" followed by at least three more capital words joined by "-";
  - "Row " or "task " before a word in capitals that starts with "EXPMATH-".

It reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and the
doc comments of src/. It skips code blocks. It does not read cobol/, PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/ or docs/sources/: COBOL names such as RM-...-OK are real there.
The key "row:" of a spec file is not read: no page shows it.
"""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to. Each entry: file name -> reason.
# Empty: no page-facing file in the current scan needs an entry.
WORK_NOTES: dict[str, str] = {}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bEXPMATH(?:-[A-Z0-9]+){3,}\b")
TASK_WORD = re.compile(r"\b(?:Row|task)\s+EXPMATH-[A-Z0-9]")
CITATION = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")
DOC_COMMENT = re.compile(r"^\s*(?://[/!])")
FENCE = re.compile(r"^\s*(```|~~~)")


def check_line(name: str, number: int, text: str) -> list[str]:
    found = []
    if PLAN_ROW.search(text):
        found.append(f"{name}:{number}: 'plan row' is a work word; say what the row does")
    if TASK_NAME.search(text):
        found.append(f"{name}:{number}: a task name is a work word; remove it")
    if TASK_WORD.search(text):
        found.append(f"{name}:{number}: 'Row' or 'task' before a task name; remove it")
    return found


def check_markdown(path: Path, rel: str) -> list[str]:
    out = []
    in_code = False
    for number, line in enumerate(path.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
        if FENCE.match(line):
            in_code = not in_code
            continue
        if not in_code:
            out += check_line(rel, number, line)
    return out


def check_spec(path: Path, rel: str) -> list[str]:
    out = []
    for number, line in enumerate(path.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
        if CITATION.match(line):
            out += check_line(rel, number, line)
    return out


def check_src(path: Path, rel: str) -> list[str]:
    out = []
    for number, line in enumerate(path.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
        if DOC_COMMENT.match(line):
            out += check_line(rel, number, line)
    return out


def targets(root: Path) -> list[tuple[Path, str]]:
    """Return (path, kind) pairs; kind is 'md', 'spec' or 'src'."""
    files: list[tuple[Path, str]] = []
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            files.append((root / name, "md"))
    for p in sorted(root.glob("*/README.md")):
        files.append((p, "md"))
    for p in sorted((root / "docs").glob("*.md")):
        if p.name not in WORK_NOTES:
            files.append((p, "md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        base = root / folder
        if base.is_dir():
            files += [(p, "md") for p in sorted(base.rglob("*")) if p.is_file()]
    files += [(p, "spec") for p in sorted((root / "spec").glob("*.yaml"))]
    files += [(p, "src") for p in sorted((root / "src").rglob("*.rs"))]
    return files


def run(root: Path) -> list[str]:
    problems: list[str] = []
    for path, kind in targets(root):
        rel = path.relative_to(root).as_posix()
        if kind == "md":
            problems += check_markdown(path, rel)
        elif kind == "spec":
            problems += check_spec(path, rel)
        else:
            problems += check_src(path, rel)
    return problems


def self_test() -> None:
    # Fails on "plan row", in prose and in a citation field.
    assert check_line("x.md", 1, "the plan row of this task"), "plan row must fail"
    assert check_line("x.md", 2, "Plan rows are listed")
    # Fails on a task name.
    assert check_line("x.md", 3, "see EXPMATH-PAGES-SAY-WHAT-A-USER-CAN-DO-TODAY"), "task name must fail"
    # Fails on "Row " or "task " before a task name, even with a short name.
    assert check_line("x.md", 4, "Row EXPMATH-SHORT-NAME here")
    assert check_line("x.md", 5, "the task EXPMATH-AB-CD-EF")
    # Passes on a COBOL name and on ordinary text.
    assert not check_line("x.md", 6, "COBOL data name RM-SAMPLE-LOOP-OK is real"), "COBOL name must pass"
    assert not check_line("x.md", 7, "The planner row says nothing here")
    # Passes on a short EXPMATH word that is not a task name.
    assert not check_line("x.md", 8, "EXPMATH-0.1 is a crate version")
    # Whole-file checks: code blocks are skipped; spec key row: is not read.
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        (base / "docs").mkdir()
        (base / "docs" / "a.md").write_text(
            "ok\n```\nplan row inside code\n```\nplan row outside\n", encoding="utf-8")
        found = check_markdown(base / "docs" / "a.md", "docs/a.md")
        assert found == ["docs/a.md:5: 'plan row' is a work word; say what the row does"], found
        (base / "spec").mkdir()
        (base / "spec" / "s.yaml").write_text(
            "row: EXPMATH-FAREY-NEIGHBORS-AND-SIMPLEST-BETWEEN\n"
            "citations:\n  - source: \"the plan row X\"\n", encoding="utf-8")
        found = check_spec(base / "spec" / "s.yaml", "spec/s.yaml")
        assert len(found) == 1 and found[0].startswith("spec/s.yaml:3:"), found
    print("check_user_text: self-test passed")


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    problems = run(ROOT)
    for line in problems:
        print(line, file=sys.stderr)
    if problems:
        print(f"check_user_text: {len(problems)} work word(s) in user text", file=sys.stderr)
        return 1
    print("check_user_text: user text has no work words")
    return 0


if __name__ == "__main__":
    sys.exit(main())
