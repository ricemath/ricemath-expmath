#!/usr/bin/env python3
"""Require Usage, Examples, See also, and (for Result) Errors on public functions.

Scan src/**/*.rs without dependencies. Restricted visibility and trait methods
without an explicit `pub` are outside this check. Only /// documentation counts;
headings inside fenced examples do not count. --root supports isolated test trees.
"""

import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r'(?P<doc>///(?!/)[^\n]*)|//[^\n]*|(?P<block>/\*)'
    r'|r(?P<hashes>\#*)"[\s\S]*?"(?P=hashes)'
    r'|"(?:\\[\s\S]|[^"\\])*"'
    r"|'(?:\\[^\n]|[^'\\\n])'"
    r'|[A-Za-z_][A-Za-z_0-9]*|[^\s]'
)
REQUIRED = ("Usage", "Examples", "See also")


def tokens(text: str) -> list[tuple[str, int]]:
    """Tokenize Rust, preserving doc lines and locations but hiding quoted text."""
    result: list[tuple[str, int]] = []
    position = 0
    line = 1
    while match := TOKEN.search(text, position):
        line += text.count("\n", position, match.start())
        value = match.group()
        end = match.end()
        if match.group("block"):
            depth = 1
            while depth and end < len(text):
                if text.startswith("/*", end):
                    depth += 1
                    end += 2
                elif text.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
        elif match.group("doc") or not value.startswith("//"):
            if value.startswith(('"', "'")) or match.group("hashes") is not None:
                value = "<literal>"
            result.append((value, line))
        line += text.count("\n", match.start(), end)
        position = end
    return result


def sections(docs: list[str]) -> set[str]:
    """Read level-one Markdown headings outside backtick or tilde fences."""
    found: set[str] = set()
    fence = ""
    for doc in docs:
        content = doc[3:].strip()
        marker = re.match(r"(`{3,}|~{3,})", content)
        if marker:
            run = marker.group()
            if not fence:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = ""
        elif not fence and (heading := re.fullmatch(r"#\s+(.+?)(?:\s+#+)?", content)):
            found.add(heading.group(1))
    return found


def returns_result(items: list[tuple[str, int]], start: int) -> bool:
    """Inspect the return type after the balanced generic and parameter lists."""
    angle = 0
    index = start
    while index < len(items):
        value = items[index][0]
        if value == "(" and angle == 0:
            break
        angle += (value == "<") - (value == ">")
        index += 1
    depth = 1
    index += 1
    while index < len(items) and depth:
        value = items[index][0]
        depth += (value == "(") - (value == ")")
        index += 1
    tail: list[str] = []
    for value, _ in items[index:]:
        if value in {"{", ";", "where"}:
            break
        tail.append(value)
    return re.match(r"->(?:(?:[A-Za-z_]\w*)::)*Result<", "".join(tail)) is not None


def check_source(text: str, path: str) -> list[str]:
    """Return file:line diagnostics for undocumented public function sections."""
    items = tokens(text)
    faults: list[str] = []
    docs: list[str] = []
    index = 0
    while index < len(items):
        value, line = items[index]
        if value.startswith("///"):
            docs.append(value)
        elif value == "#" and index + 1 < len(items) and items[index + 1][0] == "[":
            depth = 1
            index += 2
            while index < len(items) and depth:
                value = items[index][0]
                depth += (value == "[") - (value == "]")
                index += 1
            continue
        else:
            cursor = index + 1
            if value == "pub":
                while cursor < len(items) and items[cursor][0] in {
                    "async", "const", "unsafe", "extern", "<literal>",
                }:
                    cursor += 1
                if cursor < len(items) and items[cursor][0] == "fn":
                    required = REQUIRED
                    if returns_result(items, cursor + 1):
                        required = (*REQUIRED, "Errors")
                    found = sections(docs)
                    missing = [f"# {name}" for name in required if name not in found]
                    if missing:
                        faults.append(f"{path}:{line}: missing {', '.join(missing)}")
            docs = []
        index += 1
    return faults


def main() -> int:
    """Check each Rust source file and return a failing status for missing sections."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    root = parser.parse_args().root
    # Generated forms inherit the documentation of their plain functions.
    files = sorted(p for p in (root / "src").rglob("*.rs")
                   if not p.is_relative_to(root / "src/generated"))
    if not files:
        print(f"{root / 'src'}: no Rust source files")
        return 1
    faults = [
        fault
        for path in files
        for fault in check_source(
            path.read_text(encoding="utf-8"), path.relative_to(root).as_posix(),
        )
    ]
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print("public function documentation: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
