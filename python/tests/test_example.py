"""Check the Python example against docs/python.md and the C example block."""

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_expmath as rm

ROOT = Path(__file__).resolve().parents[2]


def block(path: str, marker: str) -> str:
    """Return the text block that follows a marker comment in a document."""
    text = (ROOT / path).read_text()
    found = re.search(re.escape(marker) + r"\n```text\n(.*?)```", text, re.DOTALL)
    assert found, f"no block after {marker} in {path}"
    return found.group(1)


def test_example_matches_document() -> None:
    """Given the example, when run, then its output equals the block of the document."""
    environment = os.environ | {"PYTHONPATH": str(ROOT / "python"), "PYTHONDONTWRITEBYTECODE": "1"}
    run = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        env=environment,
        timeout=20,
    )
    expected = block("docs/python.md", "<!-- expected output of python/examples/example.py -->")
    assert expected
    assert run.stdout == expected


def test_block_equals_c_block() -> None:
    """Given both documents, when compared, then the Python block equals the C block."""
    python = block("docs/python.md", "<!-- expected output of python/examples/example.py -->")
    c_block = block("docs/c-api.md", "<!-- expected output of capi/examples/example.c -->")
    assert python == c_block


def test_table_names_every_export() -> None:
    """Given the API table, when read, then it names every name of __all__."""
    text = (ROOT / "docs/python.md").read_text()
    missing = [name for name in vars(rm)["__all__"] if name not in text]
    assert not missing, missing
