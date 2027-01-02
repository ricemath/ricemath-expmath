"""Check the user pages (standard library only). Run: check_pages.py [--self-test]."""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-expmath/blob/main/"
_LINKS = (
    "Rust|README.md;Go|go/README.md;Python|python/README.md;"
    "JavaScript and TypeScript|wasm/js/README.md;C|docs/c-api.md;R|r/README.md;"
    "Perl|docs/perl.md;Java|java/README.md;Ada|docs/ada.md;"
    "Kotlin|kotlin/README.md;Fortran|fortran/README.md;"
    "MATLAB and Octave|docs/matlab.md;C# and .NET|csharp/README.md;"
    "Excel|docs/excel.md;PHP|php/README.md;Swift|swift/README.md;"
    "Visual Basic|vb/README.md;COBOL|cobol/README.md;Blood|blood/README.md"
)
_PAIRS = [x.split("|") for x in _LINKS.split(";")]
LANGS = "**Languages:** " + " | ".join(
    f"[{n}]({B}{p})" for n, p in _PAIRS
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the [Apache Licence 2.0]({B}LICENSE-APACHE), "
    "at your option."
)
MARK = "<!-- user-page -->"
_BAN = (
    "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X|"
    "not yet published|names no overlap"
)
BANNED = _BAN.split("|")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
TECH = "\n## Technical notes"
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
         "fortran/README.md", "java/README.md", "csharp/README.md", "cobol/README.md",
         "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
         "blood/README.md"]
PREP = "<!-- package: in preparation -->"
NAMES = ("rafter_length", "other_fn")
FN = "docs/pages/functions.md"


def norm(s: str) -> str:
    """Compare names without case, without underscores and without a module prefix."""
    return re.sub(r"[^a-z0-9]", "", s.strip().strip("`").split(".")[-1].lower())


def root_functions(root: Path) -> list[str]:
    """Return the public functions that the crate root re-exports."""
    text = (root / "src/lib.rs").read_text()
    names: list[str] = []
    for m in re.finditer(r"^pub use \w+::(\{[^}]*\}|\w+);", text, re.MULTILINE):
        names += [n.strip() for n in m.group(1).strip("{}").split(",")]
    # Generated forms follow their plain functions in each language's documentation.
    generated = {
        n for path in (root / "src/generated").glob("*.rs")
        for n in re.findall(r"^pub fn (\w+)", path.read_text(), re.MULTILINE)
    }
    return [n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n) and n not in generated]


def plain(section: str) -> str | None:
    """Return the In plain words paragraph of one section, or None."""
    m = re.search(
        r"\*\*In plain words:\*\*[ \t]*\n?(.+?)(\n\s*\n|\n- |\Z)", section, re.DOTALL
    )
    return m.group(1).strip() if m else None


def reference(root: Path, names: list[str]) -> tuple[dict[str, str], list[str]]:
    """Return the plain-words paragraph of each function, and the faults."""
    path = root / FN
    if not path.exists():
        return {}, [FN + ": missing"]
    parts = re.split(r"^### ", path.read_text(), flags=re.MULTILINE)[1:]
    found = {norm(p.split("\n")[0]): p for p in parts}
    out: dict[str, str] = {}
    errs: list[str] = []
    for n in names:
        para = plain(found.get(norm(n), ""))
        if norm(n) not in found:
            errs.append(f"{FN}: no ### header for {n}")
        elif para is None:
            errs.append(f"{FN}: no In plain words paragraph for {n}")
        else:
            out[n] = para
    return out, errs


def user_pages(root: Path) -> list[Path]:
    """Return the pages that carry the user-page line."""
    files = [root / p for p in PAGES]
    files += sorted(root.glob("docs/*.md")) + sorted(root.glob("docs/pages/*.md"))
    return [f for f in files if f.exists() and MARK in f.read_text().splitlines()]


def coverage(rel: str, text: str, words: dict[str, str]) -> list[str]:
    """Faults in the function sections of one page."""
    nots = re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE)
    skip = {norm(x) for m in nots for x in re.split(r"[,\s]+", m) if x}
    hs = [
        norm(h) for h in re.findall(r"^#{2,6}\s+`?([A-Za-z0-9_.]+)", text, re.MULTILINE)
    ]
    heads = set(hs) | {h.removeprefix("new") for h in hs}
    errs: list[str] = []
    for n, para in words.items():
        if norm(n) in skip:
            continue
        if norm(n) not in heads:
            errs.append(f"{rel}: no section for function {n}")
        elif para not in text:
            errs.append(f"{rel}: In plain words of {n} differs from functions.md")
    return errs


def check_page(root: Path, f: Path, words: dict[str, str]) -> list[str]:
    """Faults of one user page."""
    text, rel = f.read_text(), str(f.relative_to(root))
    errs = [
        f"{rel}: {w} missing or changed"
        for w, t in (("Languages line", LANGS), ("footer", FOOTER))
        if t not in text
    ]
    for line in text.split(TECH)[0].splitlines():
        if line.lstrip().startswith("|"):
            continue  # Platform availability tables are allowed to list source-only targets.
        errs.extend(
            f"{rel}: registry absence claim '{match.group(0)}'"
            for match in REGISTRY_ABSENCE.finditer(line)
        )
    if f.name not in {"functions.md", "under-construction.md"} and "\n## Release notes" not in text:
        errs.append(f"{rel}: ## Release notes missing")
    errs += [f"{rel}: banned text '{b}'" for b in BANNED if b in text.split(TECH)[0]]
    if f.name != "under-construction.md" and PREP not in text.splitlines():
        errs += coverage(rel, text, words)
    return errs


def run(root: Path) -> list[str]:
    """All faults under root."""
    words, errs = reference(root, root_functions(root))
    for f in user_pages(root):
        errs += check_page(root, f, words)
    return errs


def build(d: Path, page: str) -> None:
    """Build a small tree for the self-test."""
    (d / "src").mkdir()
    (d / "docs/pages").mkdir(parents=True)
    (d / "src/lib.rs").write_text("pub use a::{rafter_length, other_fn};\n")
    fn = "".join(f"### {n}\n**In plain words:** Word {n}.\n\n" for n in NAMES)
    (d / FN).write_text(f"{LANGS}\n\n{fn}{FOOTER}\n\n{MARK}\n")
    (d / "README.md").write_text(page)


def self_test() -> int:
    """Run each fault case; return the count of cases that fail."""
    good = (
        f"{LANGS}\n### RafterLength\n**In plain words:** Word rafter_length.\n\n"
        f"### otherFn\n**In plain words:** Word other_fn.\n\n## Release notes\n{FOOTER}\n\n"
        f"{MARK}\n## Technical notes\nPLAN.md\n"
    )
    prep = good[: good.index("###")] + f"{PREP}\n" + good[good.index("## Release"):]
    r, o = good.replace, "### otherFn"
    cases = [
        ("good", good, ""),
        ("missing function", r(o, "### zzz"), "no section for function"),
        ("not in language", r(o, "Not in this language: other_fn\n"), ""),
        ("changed words", r("Word other_fn.", "Changed."), "differs from"),
        ("no footer", r("justanyone.com", "x.com"), "footer"),
        ("no languages", r("**Languages:**", "Languages:"), "Languages line"),
        ("no release notes", r("## Release notes", "## Notes"), "Release notes"),
        ("banned", r(o, "fixture\n" + o), "banned text 'fixture'"),
        (
            "registry absence",
            r(o, "The package is not on NuGet yet.\n" + o),
            "registry absence claim",
        ),
        ("platform registry note", r(o, "| source | not on PyPI yet |\n" + o), ""),
        ("in preparation", prep, ""),
        ("prep mark gone", prep.replace(PREP + "\n", ""), "no section for function"),
    ]
    bad = 0
    for name, page, want in cases:
        with tempfile.TemporaryDirectory() as t:
            d = Path(t)
            build(d, page)
            errs = run(d)
            ok = any(want in e for e in errs) if want else not errs
            print(("ok    " if ok else "FAIL  ") + name, "" if ok else errs)
            bad += not ok
    with tempfile.TemporaryDirectory() as t:
        d = Path(t)
        build(d, good)
        (d / "src/generated").mkdir()
        (d / "src/generated/a.rs").write_text("pub fn rafter_length_ratio() {}\n")
        (d / "src/lib.rs").write_text(
            "pub use a::{rafter_length, other_fn, rafter_length_ratio, handwritten_f32};\n"
        )
        # Only names declared by the generator inherit their plain function's page.
        ok = root_functions(d) == [*NAMES, "handwritten_f32"]
        print(("ok    " if ok else "FAIL  ") + "generated forms follow plain functions")
        bad += not ok
    return bad


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(1 if self_test() else 0)
    problems = run(Path(__file__).resolve().parent.parent)
    print("\n".join(problems) or "pages ok")
    sys.exit(1 if problems else 0)
