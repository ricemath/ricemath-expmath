"""Run each Python block on the worked examples page and check its printed result."""

import contextlib
import io
import re
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs/pages/examples.md"


def test_python_blocks_match_printed_results() -> None:
    """Given the page, when each Python block runs, then its result matches the text block."""
    text = PAGE.read_text(encoding="utf-8")
    examples = re.findall(r"^## .+?\n(.*?)(?=^## |\Z)", text, re.MULTILINE | re.DOTALL)
    assert len(examples) >= 3
    scripts = [
        ROOT / "python/examples/worked_circle.py",
        ROOT / "python/examples/worked_panel.py",
        ROOT / "python/examples/worked_growth.py",
    ]
    assert len(examples) == len(scripts)
    for index, (example, script) in enumerate(zip(examples, scripts, strict=True), 1):
        python = re.search(r"```python\n(.*?)\n```", example, re.DOTALL)
        result = re.search(r"```text\n(.*?)\n```", example, re.DOTALL)
        assert python, f"example {index} has no Python block"
        assert result, f"example {index} has no printed result"
        assert script.read_text(encoding="utf-8").rstrip() == python.group(1)
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            runpy.run_path(str(script), run_name="__main__")
        assert output.getvalue().rstrip("\n") == result.group(1)
