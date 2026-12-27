"""Make php/src/declarations.h from the C header (standard library only).

Run: python3 tools/gen_php.py [--check]. With --check, compare and write nothing.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_expmath.h"
TARGET = ROOT / "php/src/declarations.h"
NOTE = "/* Made by tools/gen_php.py from capi/include/ricemath_expmath.h. Do not edit. */\n"


def strip_comments(text: str) -> str:
    """Return the text without block comments."""
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def declarations(text: str) -> list[str]:
    """Return each struct type and function declaration, once, in header order."""
    body = strip_comments(text)
    pattern = re.compile(
        r"^typedef struct [^{]*\{.*?^\} \w+;$|^(?:const )?\w+ \*?rm_expmath_\w+\([^;]*\);$",
        re.DOTALL | re.MULTILINE,
    )
    out: list[str] = []
    for found in pattern.finditer(body):
        item = found.group(0).strip()
        if item not in out:
            out.append(item)
    return out


def render(text: str) -> str:
    """Return the full text of the declarations file."""
    items = declarations(text)
    return NOTE + "\n".join(items) + "\n"


def main(argv: list[str]) -> int:
    """Write the file, or with --check compare it; return the exit code."""
    wanted = render(HEADER.read_text())
    if "--check" in argv:
        current = TARGET.read_text() if TARGET.exists() else ""
        if current != wanted:
            message = "php/src/declarations.h is not current: run python3 tools/gen_php.py"
            print(message, file=sys.stderr)
            return 1
        return 0
    TARGET.write_text(wanted)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
