"""Check native Blood package policy and fresh compiler test summaries offline."""

import re
import sys
import tomllib
from pathlib import Path

MATH = [
    "exp",
    "exp2",
    "expm1",
    "ln",
    "log1p",
    "log2",
    "log10",
    "pow",
    "sin",
    "cos",
    "sin_cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "cbrt",
    "hypot",
    "erf",
    "erfc",
]
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|[A-Za-z_]\w*|[^\s]')


def uncomment(text: str) -> str:
    """Remove nested block and line comments while preserving strings and line breaks."""
    out = []
    pos, depth = 0, 0
    while pos < len(text):
        pair = text[pos : pos + 2]
        if depth:
            if pair == "/*":
                depth += 1
                pos += 2
            elif pair == "*/":
                depth -= 1
                pos += 2
            else:
                out.append("\n" if text[pos] == "\n" else " ")
                pos += 1
        elif pair == "/*":
            depth = 1
            pos += 2
        elif pair == "//":
            end = text.find("\n", pos)
            pos = len(text) if end < 0 else end
        elif text[pos] == '"':
            match = TOKEN.match(text, pos)
            if match is None:
                message = "unterminated string"
                raise ValueError(message)
            out.append(match[0])
            pos = match.end()
        else:
            out.append(text[pos])
            pos += 1
    if depth:
        message = "unterminated comment"
        raise ValueError(message)
    return "".join(out)


def code(path: Path) -> str:
    """Return comment-free source with token boundaries normalized."""
    try:
        return " ".join(TOKEN.findall(uncomment(path.read_text())))
    except (OSError, ValueError) as error:
        message = f"{path}: {error}"
        raise SystemExit(message) from error


def require(path: Path, condition: object, reason: str) -> None:
    """Name the offending file on every policy failure."""
    if not condition:
        message = f"{path}: {reason}"
        raise SystemExit(message)


def policy() -> None:
    """Reject foreign linkage, unpinned packages and non-native library operations."""
    workspace = Path("blood/workspace.blood")
    require(
        workspace,
        code(workspace)
        == ('Workspace { members : [ "expmath" , "check" ] , toolchain : "0.0.25" }'),
        "expected expmath/check workspace pinned to Blood 0.0.25",
    )
    library = Path("blood/expmath/package.blood")
    version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
    require(
        library,
        code(library)
        == (f'Package {{ name : "ricemath_expmath" , version : "{version}" , caps : [ ] }}'),
        "version must match Cargo.toml; caps must be []; no deps or test_deps",
    )
    for path in sorted(Path("blood").rglob("*")):
        if path.is_file() and ".blood" not in path.parts:
            require(
                path,
                path.suffix.lower()
                not in {
                    ".c",
                    ".h",
                    ".cc",
                    ".cpp",
                    ".cxx",
                    ".hpp",
                    ".rs",
                    ".a",
                    ".so",
                    ".dll",
                    ".dylib",
                    ".o",
                    ".obj",
                    ".lib",
                    ".rlib",
                },
                "C or Rust source and linkage artifacts are forbidden",
            )
    for path in sorted(Path("blood").rglob("*.blood")):
        if ".blood" in path.parts:
            continue
        source = code(path)
        # String contents cannot declare a foreign symbol or access the host.
        body = re.sub(r'"(?:\\.|[^"\\])*"', '""', source)
        require(path, re.search(r"\bextern\b", body) is None, "extern is forbidden")
        if path.name == "package.blood":
            require(path, re.search(r"\bffi\b", body) is None, "ffi is forbidden")
        if path.is_relative_to("blood/expmath") and path.name != "package.blood":
            for name in MATH:
                require(
                    path,
                    re.search(rf"\.\s*{name}\s*\(", body) is None,
                    f"standard math call {name} is forbidden",
                )
                require(
                    path,
                    re.search(rf"\bstd\s*\.\s*\w+\s*\.\s*{name}\b", body) is None,
                    f"standard math reference {name} is forbidden",
                )
            if not path.name.endswith("_tests.blood"):
                require(
                    path,
                    re.search(r"\bstd\s*\.\s*sys\s*\.", body) is None,
                    "non-test library system access is forbidden",
                )
    record = Path("blood/COMPILER-BUGS.md")
    text = record.read_text()
    require(
        record,
        text.startswith("# ") and "<!-- user-page -->" not in text,
        "expected developer record, not a user page",
    )
    for word in (
        "Blood developers",
        "Parts of a section",
        "reproducer",
        "package.blood",
        "Exact commands",
        "blood --version",
        "architecture",
        "Expected output",
        "Actual output",
        "Workaround",
        "Notes",
    ):
        require(record, word in text, f"missing checklist item: {word}")
    print("Blood package policy: ok")


def tests(output: str, root: str) -> None:
    """Require every declared test to execute now, rather than reuse stored results."""
    count = sum(
        len(re.findall(r'^\s*test\s+"', uncomment(path.read_text()), re.MULTILINE))
        for path in Path(root).rglob("*.blood")
        if ".blood" not in path.parts
    )
    summaries = re.findall(
        r"picked=(\d+) executed=(\d+) passed=(\d+) failed=(\d+) skipped=(\d+) refused=(\d+)",
        output,
    )
    if (
        count == 0
        or len(summaries) != 1
        or tuple(map(int, summaries[0])) != (count, count, count, 0, 0, 0)
    ):
        message = (
            f"Blood test summary: expected {count} picked/executed/passed, "
            "zero failed/skipped/refused and exactly one summary"
        )
        raise SystemExit(message)
    print(f"Blood tests: {count} declared, executed and passed")


def main() -> None:
    """Dispatch the gate's source and current-output checks."""
    if sys.argv[1:] == ["policy"]:
        policy()
    elif len(sys.argv) in (3, 4) and sys.argv[1] == "tests":
        tests(sys.argv[2], sys.argv[3] if len(sys.argv) == 4 else "blood")
    else:
        message = "usage: blood_gate.py policy | tests CURRENT_OUTPUT"
        raise SystemExit(message)


if __name__ == "__main__":
    main()
