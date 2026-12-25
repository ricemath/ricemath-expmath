"""Register of sources and methods (standard library only).

Run: python3 -I tools/bibliography.py --check | --write
The register is docs/bibliography/works.toml and docs/bibliography/functions.toml.
"""

import re
import sys
import tomllib
from pathlib import Path

B = "https://github.com/ricemath/ricemath-expmath/blob/main/"
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
RANK = {"none": 0, "via": 1, "direct": 2}
STOP = re.compile(r"^(#\[cfg\(test\)\]|mod (tests|mutation_tests)\b)")
PUB = re.compile(r"^(\s*)pub fn (\w+)")
SECTION = "/// # References"
STATE = {
    "none": "No one has read this work for this library yet.",
    "via": "It was read through another work.",
    "direct": "It was read directly.",
}
NO_LOC = (None, "", "missing")

Table = dict[str, dict]


def slug(heading: str) -> str:
    """Return the anchor of a Markdown heading."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower()).replace(" ", "-")


def public_functions(root: Path) -> dict[str, tuple[Path, int, str]]:
    """Map each public function outside test modules to (file, line index, indent)."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        for i, line in enumerate(path.read_text().splitlines()):
            if STOP.match(line):
                break
            m = PUB.match(line)
            if m:
                found[m.group(2)] = (path, i, m.group(1))
    return found


def load(root: Path) -> tuple[Table, Table, dict[str, str], set[str]]:
    """Read the register: works, functions, gap list and first gaps."""
    reg = root / "docs/bibliography"
    works = tomllib.loads((reg / "works.toml").read_text())
    funcs = tomllib.loads((reg / "functions.toml").read_text())
    gaps = {}
    for line in (root / "docs/missing-citations.txt").read_text().splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = {x.strip() for x in (reg / "first-gaps.txt").read_text().splitlines() if x.strip()}
    return works, funcs, gaps, first


def has_heading(root: Path, ref: str) -> bool:
    """Tell if `docs/methods/<m>.md#<anchor>` names a real heading."""
    path, _, anchor = ref.partition("#")
    f = root / path
    if not f.is_file() or not anchor:
        return False
    for line in f.read_text().splitlines():
        m = re.match(r"#+\s+(.*)", line)
        if m and slug(m.group(1)) == anchor:
            return True
    return False


def is_complete(name: str, funcs: Table, root: Path, seen: tuple[str, ...] = ()) -> bool:
    """Tell if a function has a complete source entry."""
    e = funcs.get(name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return is_complete(e.get("of", ""), funcs, root, (*seen, name))
    if kind in ("definition", "derived"):
        sound = bool(e.get("method")) and has_heading(root, e["method"])
        return sound and e.get("derivation") is True
    good = [
        r
        for r in e.get("refs", [])
        if r.get("read") in ("direct", "via") and r.get("locator") not in NO_LOC
    ]
    return len(good) >= 1


def check_entry(name: str, e: dict, works: Table, root: Path) -> list[str]:
    """Check one function entry."""
    errs = []
    kind = e.get("kind")
    if kind not in KINDS:
        errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        return errs
    if not has_heading(root, e.get("method", "")):
        errs.append(
            f"{name}: method heading missing; write the section and set "
            'method = "docs/methods/<module>.md#<heading>"',
        )
    for r in e.get("refs", []):
        w, read = r.get("work"), r.get("read")
        if w not in works:
            errs.append(f"{name}: ref names work {w!r} that is not in works.toml")
        if read not in READS:
            errs.append(f"{name}: ref read must be one of direct, via, none")
        if read == "via" and r.get("via") not in works:
            errs.append(f"{name}: read via needs `via` = the key of the work that was read")
        if read in ("direct", "via") and r.get("locator") in NO_LOC:
            errs.append(f"{name}: a {read} ref to {w} needs a locator (page, section or equation)")
    return errs


def check_gaps(
    gaps: dict[str, str],
    first: set[str],
    funcs: Table,
    pub: dict,
    root: Path,
) -> list[str]:
    """Check the gap list against the entries and first-gaps.txt."""
    errs = []
    for name, reason in sorted(gaps.items()):
        if name not in pub:
            errs.append(f"{name}: gap names no public function in src/")
        if is_complete(name, funcs, root):
            errs.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
        if name not in first:
            errs.append(f"{name}: not in first-gaps.txt; the gap list may not grow")
        if not reason:
            errs.append(f"{name}: gap needs a reason after a TAB")
    errs += [
        f"{name}: is not complete; add `{name}<TAB>reason` to docs/missing-citations.txt"
        for name in sorted(funcs)
        if name in pub and name not in gaps and not is_complete(name, funcs, root)
    ]
    return errs


def check(root: Path) -> list[str]:
    """Return every fault of the register as a message."""
    errs = []
    works, funcs, gaps, first = load(root)
    pub = public_functions(root)
    errs += [
        f"{name}: no entry; add it to docs/bibliography/functions.toml "
        "or a line `name<TAB>reason` to docs/missing-citations.txt"
        for name in sorted(pub)
        if name not in funcs and name not in gaps
    ]
    for name, e in sorted(funcs.items()):
        if name not in pub:
            errs.append(f"{name}: entry names no public function in src/")
            continue
        errs += check_entry(name, e, works, root)
        if e.get("kind") == "same-as" and e.get("of") not in funcs:
            errs.append(f"{name}: same-as needs `of` = the plain function with an entry")
    errs += check_gaps(gaps, first, funcs, pub, root)
    errs += spec_check(root, works, funcs)
    if not errs:
        for rel, text in outputs(root, works, funcs, gaps, pub).items():
            p = root / rel
            if not p.is_file() or p.read_text() != text:
                errs.append(f"{rel}: differs from the generated text; run bibliography.py --write")
    return errs


def best_read(key: str, funcs: Table) -> str:
    """Return the strongest read state that the register gives to a work."""
    best = "none"
    for e in funcs.values():
        for r in e.get("refs", []):
            if r.get("work") == key and RANK[r.get("read", "none")] > RANK[best]:
                best = r["read"]
    return best


def spec_check(root: Path, works: Table, funcs: Table) -> list[str]:
    """Check that a spec citation with `work: key` claims no more than the register."""
    errs = []
    for path in sorted((root / "spec").glob("*.yaml")):
        work = None
        for line in path.read_text().splitlines():
            m = re.match(r"\s*(?:-\s+)?work:\s*(\S+)", line)
            if m:
                work = m.group(1).strip("\"'")
                if work not in works:
                    errs.append(f"{path.name}: citation names work {work!r} not in works.toml")
                    work = None
                continue
            m = re.match(r"\s*read:\s*(\S+)", line)
            if m and work:
                if RANK.get(m.group(1), 9) > RANK[best_read(work, funcs)]:
                    errs.append(f"{path.name}: read {m.group(1)} for {work} exceeds the register")
                work = None
    return errs


def short(authors: list[str]) -> str:
    """Return the family names of the authors in plain words."""
    names = [a.split(",")[0] for a in authors]
    return names[0] if len(names) == 1 else ", ".join(names[:-1]) + " and " + names[-1]


def ref_lines(e: dict, works: Table) -> list[str]:
    """Return one plain line for each ref of an entry."""
    out = []
    for r in e.get("refs", []):
        if r.get("work") not in works:
            continue
        w = works[r["work"]]
        loc = "no locator yet" if r.get("locator") in NO_LOC else r["locator"]
        out.append(
            f"{short(w['authors'])} ({w['year']}), {w['title']}; {r.get('role', 'see-also')}; "
            f"{loc}. {STATE[r['read']]}",
        )
    return out or ["No source has been read for this method yet."]


def bib_text(works: Table) -> str:
    """Return the BibTeX text of the works."""
    bib = []
    for key, w in sorted(works.items()):
        f = [
            f"  author = {{{' and '.join(w['authors'])}}}",
            f"  title = {{{w['title']}}}",
            f"  year = {{{w['year']}}}",
        ]
        for k, bk in (
            ("container", "journal"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("doi", "doi"),
        ):
            if k in w:
                f.append(f"  {bk} = {{{w[k]}}}")
        bib.append(f"@article{{{key},\n" + ",\n".join(f) + "\n}\n")
    return "\n".join(bib)


def page_text(root: Path, works: Table, funcs: Table, gaps: dict[str, str], pub: dict) -> str:
    """Return the text of docs/pages/bibliography.md."""
    page = [
        "# Sources and methods",
        "",
        (
            "Each work below is a source of a method in this library. The state says if anyone "
            "read it for the function. A function with no read source stays on the list of "
            "open gaps."
        ),
        "",
    ]
    for key, w in sorted(works.items()):
        users = sorted(
            n for n, e in funcs.items() if any(r.get("work") == key for r in e.get("refs", []))
        )
        place = ", ".join(str(w[k]) for k in ("container", "volume", "pages") if k in w)
        doi = f" DOI: [{w['doi']}](https://doi.org/{w['doi']})." if "doi" in w else ""
        links = ", ".join(f"[{n}](functions.md#{n})" for n in users) or "none yet"
        page += [
            f"## {w['title']}",
            "",
            f"{', '.join(w['authors'])} ({w['year']}). {place}.{doi}",
            "",
            f"Publication data checked: {w.get('checked', 'no')}. {STATE[best_read(key, funcs)]}",
            "",
            f"Functions: {links}",
            "",
        ]
    done = sum(1 for n in pub if is_complete(n, funcs, root))
    count = f"{len(pub) - done} of {len(pub)} public functions are not yet complete:"
    page += ["## Open gaps", "", count, ""]
    page += [f"- {n}: {r}" for n, r in sorted(gaps.items())]
    return "\n".join(page) + "\n"


def functions_page(text: str, works: Table, funcs: Table, gaps: dict[str, str]) -> str:
    """Return docs/pages/functions.md with one Sources line below each function heading."""
    res = []
    for ln in text.split("\n"):
        if ln.startswith("**Sources:**"):
            continue
        res.append(ln)
        m = re.match(r"### (\w+)$", ln)
        if m and m.group(1) in funcs:
            res.append("**Sources:** " + " ".join(ref_lines(funcs[m.group(1)], works)))
        elif m and m.group(1) in gaps:
            res.append("**Sources:** No source has been read for this method yet.")
    return "\n".join(res)


def readme_text(text: str, done: int, total: int) -> str | None:
    """Return README.md with the true counts and a link, or None when it has no footer."""
    line = (
        f"**Sources:** {done} of {total} public functions have a complete source entry. "
        f"See the [list of sources and open gaps]({B}docs/pages/bibliography.md)."
    )
    res, skip = [], False
    for x in text.split("\n"):
        if x.startswith("**Sources:**"):
            skip = True
            continue
        if skip and x == "":
            skip = False
            continue
        skip = False
        res.append(x)
    at = next(
        (
            i
            for i, x in enumerate(res)
            if x.startswith("---") and "justanyone.com" in "".join(res[i : i + 2])
        ),
        None,
    )
    if at is None:
        return None
    res[at:at] = [line, ""]
    return "\n".join(res)


def outputs(
    root: Path,
    works: Table,
    funcs: Table,
    gaps: dict[str, str],
    pub: dict,
) -> dict[str, str]:
    """Return the text of every file that --write makes."""
    out = {
        "docs/bibliography/works.bib": bib_text(works),
        "docs/pages/bibliography.md": page_text(root, works, funcs, gaps, pub),
    }
    fp = root / "docs/pages/functions.md"
    if fp.is_file():
        out["docs/pages/functions.md"] = functions_page(fp.read_text(), works, funcs, gaps)
    rp = root / "README.md"
    if rp.is_file():
        done = sum(1 for n in pub if is_complete(n, funcs, root))
        text = readme_text(rp.read_text(), done, len(pub))
        if text is not None:
            out["README.md"] = text
    return out | rustdoc(root, works, funcs, pub)


def strip_section(lines: list[str], k: int, j: int) -> int:
    """Remove an old References block between doc start k and attribute start j; return new j."""
    for s in range(k, j):
        if lines[s].strip() == SECTION:
            s0 = s - 1 if s > k and lines[s - 1].strip() == "///" else s
            del lines[s0:j]
            return s0
    return j


def rustdoc(root: Path, works: Table, funcs: Table, pub: dict) -> dict[str, str]:
    """Return each source file with a `# References` section at the end of each function doc."""
    by_file: dict[Path, list[tuple[int, str, str]]] = {}
    for name, (path, i, indent) in pub.items():
        by_file.setdefault(path, []).append((i, name, indent))
    res = {}
    for path, items in by_file.items():
        lines = path.read_text().split("\n")
        for i, name, indent in sorted(items, reverse=True):
            j = i
            while j > 0 and lines[j - 1].lstrip().startswith("#["):
                j -= 1
            k = j
            while k > 0 and lines[k - 1].lstrip().startswith("///"):
                k -= 1
            if k == j:
                continue
            j = strip_section(lines, k, j)
            e = funcs.get(name, {})
            body = ref_lines(e, works)
            if e.get("method"):
                body.append(f"Method steps: `{e['method']}`")
            block = [f"{indent}///", f"{indent}{SECTION}", f"{indent}///"]
            lines[j:j] = block + [f"{indent}/// - {x}" for x in body]
        res[str(path.relative_to(root))] = "\n".join(lines)
    return res


def main(argv: list[str]) -> int:
    """Run --check (default) or --write."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--write" in argv:
        works, funcs, gaps, _ = load(root)
        for rel, text in outputs(root, works, funcs, gaps, public_functions(root)).items():
            (root / rel).write_text(text)
        return 0
    errs = check(root)
    for e in errs:
        print("bibliography: " + e, file=sys.stderr)
    if not errs:
        print("bibliography: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
