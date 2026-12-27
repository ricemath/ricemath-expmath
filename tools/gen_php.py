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
    lines = [ln for ln in body.splitlines() if not ln.lstrip().startswith("#")]
    joined = "\n".join(lines)
    start = joined.index("typedef struct")
    end = joined.index('#ifdef') if "#ifdef" in joined else len(joined)
    block = joined[start:end]
    block = block.replace('}\n', "}\n", 1)
    block = re.sub(r"\n}\s*$", "", block.rstrip()) if block.rstrip().endswith("}") and \
        "rm_expmath_error_detail;" not in block.rstrip()[-40:] else block
    out: list[str] = []
    seen: set[str] = set()
    for chunk in re.split(r"(?<=;)\s*\n", block):
        item = chunk.strip()
        if not item or item == "}":
            continue
        if item not in seen:
            seen.add(item)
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
