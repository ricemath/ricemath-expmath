"""Run each Python block on the worked examples page and check its printed result."""

import subprocess
import sys
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs/pages/examples.md"


def test_python_blocks_match_printed_results() -> None:
    """Given the page, when each Python block runs, then its result matches the text block."""
    text = PAGE.read_text(encoding="utf-8")
    examples = re.findall(
        r"^## .+?\n(.*?)(?=^## |\Z)", text, re.MULTILINE | re.DOTALL
    )
    assert len(examples) >= 3
    for index, example in enumerate(examples, 1):
        python = re.search(r"```python\n(.*?)\n```", example, re.DOTALL)
        result = re.search(r"```text\n(.*?)\n```", example, re.DOTALL)
        assert python, f"example {index} has no Python block"
        assert result, f"example {index} has no printed result"
        run = subprocess.run(
            [sys.executable, "-c", python.group(1)],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=True,
            timeout=20,
        )
        assert run.stdout.rstrip("\n") == result.group(1)
