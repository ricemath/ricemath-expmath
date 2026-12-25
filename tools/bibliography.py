"""Register of sources and methods (standard library only).

Run: python3 -I tools/bibliography.py --check | --write | --self-test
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


def slug(heading):
    s = re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower())
    return s.replace(" ", "-")


def public_functions(root):
    """Map name -> (file, line index, indent) for each public function outside test modules."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        for i, line in enumerate(path.read_text().splitlines()):
            if STOP.match(line):
                break
            m = PUB.match(line)
            if m:
                found[m.group(2)] = (path, i, m.group(1))
    return found


def load(root):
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


def headings(root, ref):
    """True when the method reference 'docs/methods/<m>.md#<anchor>' names a real heading."""
    path, _, anchor = ref.partition("#")
    f = root / path
    if not f.is_file() or not anchor:
        return False
    for line in f.read_text().splitlines():
        m = re.match(r"#+\s+(.*)", line)
        if m and slug(m.group(1)) == anchor:
            return True
    return False


def is_complete(name, funcs, root, seen=()):
    e = funcs.get(name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return is_complete(e.get("of", ""), funcs, root, (*seen, name))
    if kind in ("definition", "derived"):
        return bool(e.get("method")) and headings(root, e["method"]) and e.get("derivation") is True
    good = [r for r in e.get("refs", []) if r.get("read") in ("direct", "via")
            and r.get("locator") not in (None, "", "missing")]
    return len(good) >= 1


def check(root):
    errs = []
    works, funcs, gaps, first = load(root)
    pub = public_functions(root)
    for name in sorted(pub):
        if name not in funcs and name not in gaps:
            errs.append(f"{name}: no entry; add it to docs/bibliography/functions.toml "
                        "or a line `name<TAB>reason` to docs/missing-citations.txt")
    for name, e in sorted(funcs.items()):
        if name not in pub:
            errs.append(f"{name}: entry names no public function in src/")
            continue
        kind = e.get("kind")
        if kind not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if e.get("of") not in funcs:
                errs.append(f"{name}: same-as needs `of` = the plain function with an entry")
            continue
        if not headings(root, e.get("method", "")):
            errs.append(f"{name}: method heading missing; write the section and set "
                        "method = \"docs/methods/<module>.md#<heading>\"")
        for r in e.get("refs", []):
            w, read = r.get("work"), r.get("read")
            if w not in works:
                errs.append(f"{name}: ref names work {w!r} that is not in works.toml")
            if read not in READS:
                errs.append(f"{name}: ref read must be one of direct, via, none")
            if read == "via" and r.get("via") not in works:
                errs.append(f"{name}: read via needs `via` = the key of the work that was read")
            if read in ("direct", "via") and r.get("locator") in (None, "", "missing"):
                errs.append(f"{name}: a {read} ref to {w} needs a locator (page, section or equation)")
    for name, reason in sorted(gaps.items()):
        if name not in pub:
            errs.append(f"{name}: gap names no public function in src/")
        if is_complete(name, funcs, root):
            errs.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
        if name not in first:
            errs.append(f"{name}: not in first-gaps.txt; the gap list may not grow")
        if not reason:
            errs.append(f"{name}: gap needs a reason after a TAB")
    for name in sorted(funcs):
        if name in pub and name not in gaps and not is_complete(name, funcs, root):
            errs.append(f"{name}: is not complete; add `{name}<TAB>reason` to docs/missing-citations.txt")
    errs += spec_check(root, works, funcs)
    if not errs:
        for rel, text in outputs(root, works, funcs, gaps, pub).items():
            p = root / rel
            if not p.is_file() or p.read_text() != text:
                errs.append(f"{rel}: differs from the generated text; run tools/bibliography.py --write")
    return errs


def best_read(works_key, funcs):
    best = "none"
    for e in funcs.values():
        for r in e.get("refs", []):
            if r.get("work") == works_key and RANK[r.get("read", "none")] > RANK[best]:
                best = r["read"]
    return best


def spec_check(root, works, funcs):
    """A spec citation with `work: key` names a real work and claims no more than the register."""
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
                    errs.append(f"{path.name}: read {m.group(1)} for {work} is more than the register says")
                work = None
    return errs


STATE = {"none": "No one has read this work for this library yet.",
         "via": "It was read through another work.", "direct": "It was read directly."}


def short(authors):
    names = [a.split(",")[0] for a in authors]
    return names[0] if len(names) == 1 else ", ".join(names[:-1]) + " and " + names[-1]


def ref_lines(name, e, works):
    out = []
    for r in e.get("refs", []):
        if r.get("work") not in works:
            continue
        w = works[r["work"]]
        loc = "no locator yet" if r.get("locator") in (None, "", "missing") else r["locator"]
        out.append(f"{short(w['authors'])} ({w['year']}), {w['title']}; {r.get('role', 'see-also')}; "
                   f"{loc}. {STATE[r['read']]}")
    if not out:
        out.append("No source has been read for this method yet.")
    return out


def outputs(root, works, funcs, gaps, pub):
    out = {}
    bib = []
    for key, w in sorted(works.items()):
        f = [f"  author = {{{' and '.join(w['authors'])}}}", f"  title = {{{w['title']}}}",
             f"  year = {{{w['year']}}}"]
        for k, bk in (("container", "journal"), ("volume", "volume"), ("issue", "number"),
                      ("pages", "pages"), ("publisher", "publisher"), ("doi", "doi")):
            if k in w:
                f.append(f"  {bk} = {{{w[k]}}}")
        bib.append(f"@article{{{key},\n" + ",\n".join(f) + "\n}\n")
    out["docs/bibliography/works.bib"] = "\n".join(bib)
    page = ["# Sources and methods", "",
            "Each work below is a source of a method in this library. The state says if anyone read it "
            "for the function. A function with no read source stays on the list of open gaps.", ""]
    for key, w in sorted(works.items()):
        users = sorted(n for n, e in funcs.items() if any(r.get("work") == key for r in e.get("refs", [])))
        place = ", ".join(str(w[k]) for k in ("container", "volume", "pages") if k in w)
        doi = f" DOI: [{w['doi']}](https://doi.org/{w['doi']})." if "doi" in w else ""
        page += [f"## {w['title']}", "",
                 f"{', '.join(w['authors'])} ({w['year']}). {place}.{doi}", "",
                 f"Publication data checked: {w.get('checked', 'no')}. {STATE[best_read(key, funcs)]}", "",
                 "Functions: " + (", ".join(f"[{n}](functions.md#{n})" for n in users) or "none yet"), ""]
    done = sum(1 for n in pub if is_complete(n, funcs, root))
    page += ["## Open gaps", "", f"{len(pub) - done} of {len(pub)} public functions are not yet complete:", ""]
    page += [f"- {n}: {r}" for n, r in sorted(gaps.items())]
    out["docs/pages/bibliography.md"] = "\n".join(page) + "\n"
    fp = root / "docs/pages/functions.md"
    if fp.is_file():
        lines, res, cur = fp.read_text().split("\n"), [], None
        for ln in lines:
            if ln.startswith("**Sources:**"):
                continue
            res.append(ln)
            m = re.match(r"### (\w+)$", ln)
            if m and m.group(1) in funcs:
                res.append("**Sources:** " + " ".join(ref_lines(m.group(1), funcs[m.group(1)], works)))
            elif m and m.group(1) in gaps:
                res.append("**Sources:** No source has been read for this method yet.")
        out["docs/pages/functions.md"] = "\n".join(res)
    rp = root / "README.md"
    if rp.is_file():
        line = (f"**Sources:** {done} of {len(pub)} public functions have a complete source entry. "
                f"See the [list of sources and open gaps]({B}docs/pages/bibliography.md).")
        res, skip = [], False
        for x in rp.read_text().split("\n"):
            if x.startswith("**Sources:**"):
                skip = True
                continue
            if skip and x == "":
                skip = False
                continue
            skip = False
            res.append(x)
        at = next((i for i, x in enumerate(res) if x.startswith("---") and "justanyone.com" in "".join(res[i:i + 2])), None)
        if at is not None:
            res[at:at] = [line, ""]
            out["README.md"] = "\n".join(res)
    return out | rustdoc(root, works, funcs, pub)


def rustdoc(root, works, funcs, pub):
    res = {}
    by_file = {}
    for name, (path, i, indent) in pub.items():
        by_file.setdefault(path, []).append((i, name, indent))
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
            for s in range(k, j):
                if lines[s].strip() == SECTION:
                    s0 = s - 1 if s > k and lines[s - 1].strip() == "///" else s
                    del lines[s0:j]
                    j = s0
                    break
            e = funcs.get(name, {})
            body = ref_lines(name, e, works)
            if e.get("method"):
                body.append(f"Method steps: {e['method']}")
            block = [f"{indent}///", f"{indent}{SECTION}", f"{indent}///"] + [f"{indent}/// - {x}" for x in body]
            lines[j:j] = block
        res[str(path.relative_to(root))] = "\n".join(lines)
    return res


def main(argv):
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
