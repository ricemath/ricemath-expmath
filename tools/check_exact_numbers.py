# Exact numbers use integer fractions; cited: source marks measurements, exact-ok: reason marks
# limits, cited-begin/end marks measurements, and exact-ok-begin/end marks constant tables.
"""Reject rounded decimal literals in the explicitly scoped Rust sources."""

from __future__ import annotations

import argparse
import re
from collections import defaultdict
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

ROOT = Path(__file__).resolve().parent.parent
DIGITS = r"[0-9][0-9_]*"
INTEGER = re.compile(DIGITS)
NUMBER = re.compile(
    rf"(?:0[xob][0-9a-fA-F_]+(?:[ui](?:8|16|32|64|128|size))?"
    rf"|{DIGITS}(?:\.(?:{DIGITS}|(?![.\w])))?(?:[eE][+-]?{DIGITS})?"
    r"(?:_?(?:f(?:32|64)|[ui](?:8|16|32|64|128|size)))?)"
)
RAW = re.compile(r'(?:br|cr|r)(#*)"')
CHAR = re.compile(
    r"(?:b)?\x27(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^\x27\\\n])\x27"
)
IDENT = re.compile(r"(?:r#)?[^\W\d]\w*", re.UNICODE)
TEST_LINE = re.compile(r"[ \t]*#\[cfg\(test\)\][ \t]*\r?(?:\n|$)")
MARK = re.compile(r"(cited|exact-ok)(-begin)?:\s*(.*)")
END_MARK = re.compile(r"(cited|exact-ok)-end\s*$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth, pos = 1, start + 2
    while depth and pos < len(text):
        pair = text[pos : pos + 2]
        if pair in {"/*", "*/"}:
            depth += 1 if pair == "/*" else -1
            pos += 2
        else:
            pos += 1
    return pos


def quoted_end(text: str, start: int) -> int:
    """Skip an ordinary string, respecting escaped quotes and newlines."""
    pos = start + 1
    while pos < len(text):
        if text[pos] == '"':
            return pos + 1
        pos += 2 if text[pos] == "\\" else 1
    return len(text)


def ignored_end(text: str, pos: int) -> int | None:
    """Return the end of a comment or quoted literal, if one starts here."""
    if text.startswith("/*", pos):
        return block_end(text, pos)
    raw = RAW.match(text, pos)
    if raw:
        closing = '"' + raw[1]
        end = text.find(closing, raw.end())
        return len(text) if end < 0 else end + len(closing)
    if text[pos] == '"':
        return quoted_end(text, pos)
    char = CHAR.match(text, pos)
    return char.end() if char else None


def code_token(text: str, pos: int, previous: str) -> tuple[int, str, str]:
    """Return the end, kind and preceding-token state of one Rust code token."""
    if text.startswith("..", pos):
        end = pos + (3 if text.startswith("..=", pos) else 2)
        return end, "", text[pos:end]
    match = IDENT.match(text, pos)
    kind = ""
    if not match:
        pattern = INTEGER if previous == "." else NUMBER
        match = pattern.match(text, pos)
        if match:
            kind = "number"
    end = match.end() if match else pos + 1
    value = text[pos:end]
    return end, kind, previous if value.isspace() else value


def tokens(text: str) -> Iterator[tuple[int, str, str]]:
    """Yield numbers and line comments before a real test-module boundary."""
    pos, line, previous = 0, 1, ""
    while pos < len(text):
        if (pos == 0 or text[pos - 1] == "\n") and TEST_LINE.match(text, pos):
            return
        if text.startswith("//", pos):
            end = text.find("\n", pos)
            end = len(text) if end < 0 else end
            yield line, "comment", text[pos + 2 : end].strip()
        elif (end_ignored := ignored_end(text, pos)) is not None:
            end = end_ignored
            if not text.startswith("/*", pos):
                previous = "literal"
        else:
            end, kind, previous = code_token(text, pos, previous)
            if kind:
                yield line, kind, text[pos:end]
        line += text.count("\n", pos, end)
        pos = end


def exact_literal(literal: str) -> bool:
    """Test the decimal value exactly, without converting through a float."""
    value = literal.replace("_", "")
    if value.startswith(("0x", "0o", "0b")) or re.search(r"[ui]\d|[ui]size", value):
        return True
    decimal = "." in value or "e" in value.lower() or "f" in value
    if not decimal:
        return True
    value = re.sub(r"f(?:32|64)$", "", value)
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def marks_on_line(
    comments: list[str], active: set[str], location: str
) -> tuple[bool, list[str]]:
    """Validate explicit marks and update the active citation/table regions."""
    allowed, faults = bool(active), []
    for comment in comments:
        mark, end = MARK.fullmatch(comment), END_MARK.fullmatch(comment)
        if end:
            active.discard(end[1])
            allowed = bool(active)
        elif mark:
            if not mark[3].strip():
                faults.append(f"{location}: {mark[1]}{mark[2] or ''}: needs text")
            elif mark[2]:
                active.add(mark[1])
                allowed = True
            else:
                allowed = True
    return allowed, faults


def check_text(text: str, name: str) -> list[str]:
    """Return all invalid marks and inexact unmarked literals in Rust text."""
    lines: dict[int, list[tuple[str, str]]] = defaultdict(list)
    for line, kind, value in tokens(text):
        lines[line].append((kind, value))
    active: set[str] = set()
    faults: list[str] = []
    for line, entries in lines.items():
        location = f"{name}:{line}"
        comments = [value for kind, value in entries if kind == "comment"]
        allowed, bad_marks = marks_on_line(comments, active, location)
        faults.extend(bad_marks)
        if not allowed:
            faults.extend(
                f"{location}: literal {value} is not exact; use a fraction or mark"
                for kind, value in entries
                if kind == "number" and not exact_literal(value)
            )
    return faults


def passing_cases() -> tuple[str, ...]:
    """List every required passing form, plus lexical boundary regressions."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000; 0x1f64; 0b1u8; 0o7usize",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.3 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\n'; '\\u{31}'; b'3'; 1.; 2.0e3; 1.0f32; 0.125_f64",
        'r###"0.3 "0.2""###; br#"0.3"#; c"0.3"; "escaped \\" 0.3"',
        "/*\n#[cfg(test)]\n*/\n1.0 / 3.0",
        "// cited-begin: outer\n// exact-ok-begin: table\n// cited-end\n0.3",
    )


def failing_cases() -> tuple[str, ...]:
    """List every required failure and attempts to hide code behind literals."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: formula\n0.2\n// exact-ok-end\n0.1",
        '"// cited: fake"; 0.1',
        "/* // cited: fake */ 0.1",
        "/*\n#[cfg(test)]\n*/\n0.1",
        'r#"\n#[cfg(test)]\n"#; 0.1',
        "fn f<'a>(x: &'a f64) { 0.1; }",
        "pair.0 + 0.1",
        "1..2; 0.1",
        "1.max(2); 0.1",
        "// 0.1\n0.1",
        "'x'; 0.1",
        "'\\n'; 0.1",
        "1..0.1",
        "1..=0.1",
        "1.0..0.1",
        "pair.0..0.1",
    )


def self_test() -> None:
    """Exercise passing forms, failing forms and precise diagnostics in memory."""
    for text in passing_cases():
        assert not check_text(text, "case.rs"), text
    for text in failing_cases():
        assert check_text(text, "case.rs"), text
    assert check_text("fn f() {\n    0.3333333333333333\n}", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    assert not check_text("fn f() {\n    1.0 / 3.0\n}", "case.rs")
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check each nonempty repository-relative path and reject missing files."""
    faults: list[str] = []
    for name in (
        (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines()
    ):
        if not name.strip():
            continue
        path = root / name
        if Path(name).is_absolute() or ".." in Path(name).parts or not path.is_file():
            faults.append(f"{name}: scope path is not a repository file")
        else:
            faults.extend(check_text(path.read_text(encoding="utf-8"), name))
    return faults


def main() -> int:
    """Run the in-memory tests or check the declared source scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        faults = check_scope(ROOT)
    except (OSError, ValueError) as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if faults:
        print("\n".join(faults))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
