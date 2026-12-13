#!/usr/bin/env python3
"""Check the user pages (standard library only). Run: tools/check_pages.py [--self-test]."""
import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-expmath/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANGS = (
    "**Languages:** [Rust](" + B + "README.md) | [Go](" + B + "go/README.md) | [Python](" + B
    + "python/README.md) | [JavaScript and TypeScript](" + B + "wasm/js/README.md) | [C](" + B
    + "docs/c-api.md) | [R (under construction)](" + U + "r) | [Perl](" + B
    + "docs/perl.md) | [Java (under construction)](" + U + "java) | [Ada (under construction)](" + U
    + "ada) | [Kotlin (under construction)](" + U + "kotlin) | [Fortran (under construction)](" + U
    + "fortran) | [MATLAB and Octave](" + B + "docs/matlab.md) | [C# and .NET (under construction)]("
    + U + "csharp) | [Excel](" + B + "docs/excel.md) | [PHP (under construction)](" + U
    + "php) | [Swift (under construction)](" + U + "swift) | [Visual Basic (under construction)](" + U
    + "vb)"
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option."
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
TECH = "\n## Technical notes"
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NO_COVER = {"under-construction.md"}
NO_RELEASE = {"functions.md", "under-construction.md"}


def norm(s):
    s = s.strip().strip("`").split(".")[-1]
    return re.sub(r"[^a-z0-9]", "", s.lower())


def root_functions(root):
    text = (root / "src/lib.rs").read_text()
    names = []
    for m in re.finditer(r"^pub use \w+::(\{[^}]*\}|\w+);", text, re.M):
        names += [n.strip() for n in m.group(1).strip("{}").split(",")]
    return [n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n)]


def plain(section):
    m = re.search(r"\*\*In plain words:\*\*[ \t]*\n?(.+?)(\n\s*\n|\Z)", section, re.S)
    return m.group(1).strip() if m else None


def reference(root, names):
    """Return ({name: plain-words paragraph}, errors) from docs/pages/functions.md."""
    path = root / "docs/pages/functions.md"
    if not path.exists():
        return {}, ["docs/pages/functions.md: missing"]
    parts = re.split(r"^### ", path.read_text(), flags=re.M)[1:]
    found = {norm(p.split("\n")[0]): p for p in parts}
    out, errs = {}, []
    for n in names:
        sec = found.get(norm(n))
        if sec is None:
            errs.append("docs/pages/functions.md: no ### header for " + n)
        elif plain(sec) is None:
            errs.append("docs/pages/functions.md: no In plain words paragraph for " + n)
        else:
            out[n] = plain(sec)
    return out, errs


def user_pages(root):
    files = [root / p for p in PAGES] + sorted(root.glob("docs/*.md")) + sorted(root.glob("docs/pages/*.md"))
    return [f for f in files if f.exists() and MARK in f.read_text().splitlines()]


def check_page(root, f, words):
    text, rel, errs = f.read_text(), str(f.relative_to(root)), []
    if LANGS not in text:
        errs.append(rel + ": Languages line missing or changed")
    if FOOTER not in text:
        errs.append(rel + ": footer missing or changed")
    if f.name not in NO_RELEASE and "\n## Release notes" not in text:
        errs.append(rel + ": ## Release notes missing")
    body = text.split(TECH)[0]
    errs += [rel + ": banned text '" + b + "'" for b in BANNED if b in body]
    if f.name in NO_COVER:
        return errs
    skip = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.M):
        skip |= {norm(x) for x in re.split(r"[,\s]+", m.group(1)) if x}
    heads = set()
    for m in re.finditer(r"^#{2,6}\s+`?([A-Za-z0-9_.]+)", text, re.M):
        h = norm(m.group(1))
        heads |= {h, h[3:] if h.startswith("new") else h}
    for n, para in words.items():
        if norm(n) in skip:
            continue
        if norm(n) not in heads:
            errs.append(rel + ": no section for function " + n)
        elif para not in text:
            errs.append(rel + ": In plain words of " + n + " differs from functions.md")
    return errs


def run(root):
    words, errs = reference(root, root_functions(root))
    for f in user_pages(root):
        errs += check_page(root, f, words)
    return errs


def build(d, page):
    (d / "src").mkdir()
    (d / "docs/pages").mkdir(parents=True)
    (d / "src/lib.rs").write_text("pub use a::{rafter_length, other_fn};\npub use a::Thing;\n")
    fn = "".join("### %s\n**In plain words:** Word %s.\n\n**Result:** x\n\n" % (n, n)
                 for n in ("rafter_length", "other_fn"))
    (d / "docs/pages/functions.md").write_text(LANGS + "\n\n" + fn + FOOTER + "\n\n" + MARK + "\n")
    (d / "README.md").write_text(page)


def self_test():
    good = (LANGS + "\n### RafterLength\n**In plain words:** Word rafter_length.\n\n"
            "### otherFn\n**In plain words:** Word other_fn.\n\n## Release notes\n" + FOOTER + "\n\n" + MARK
            + "\n## Technical notes\nPLAN.md\n")
    cases = {
        "good": (good, None),
        "missing function": (good.replace("### otherFn", "### zzz"), "no section for function other_fn"),
        "not in language": (good.replace("### otherFn", "Not in this language: other_fn\n###"), None),
        "changed words": (good.replace("Word other_fn.", "Changed."), "differs from functions.md"),
        "no footer": (good.replace("justanyone.com", "x.com"), "footer"),
        "no languages": (good.replace("**Languages:**", "Languages:"), "Languages line"),
        "no release notes": (good.replace("## Release notes", "## Notes"), "Release notes"),
        "banned": (good.replace("### RafterLength", "fixture\n### RafterLength"), "banned text 'fixture'"),
    }
    bad = 0
    for name, (page, want) in cases.items():
        with tempfile.TemporaryDirectory() as t:
            d = Path(t)
            build(d, page)
            errs = run(d)
            ok = (not errs) if want is None else any(want in e for e in errs)
            print(("ok   " if ok else "FAIL ") + name, "" if ok else errs)
            bad += not ok
    with tempfile.TemporaryDirectory() as t:
        d = Path(t)
        build(d, good)
        (d / "docs/pages/functions.md").write_text("### rafter_length\nno words\n")
        errs = run(d)
        ok = any("no In plain words" in e for e in errs) and any("no ### header" in e for e in errs)
        print(("ok   " if ok else "FAIL ") + "functions.md faults")
        bad += not ok
    return bad


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(1 if self_test() else 0)
    problems = run(Path(__file__).resolve().parent.parent)
    print("\n".join(problems) or "pages ok")
    sys.exit(1 if problems else 0)
