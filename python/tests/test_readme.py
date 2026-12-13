"""Check python/README.md, the PyPI page of the package: examples, links, sections and text."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON_DIR = Path(__file__).resolve().parent.parent
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
BLOCKS = FENCE.findall(README)
PAIRS = [
    (BLOCKS[i][1], BLOCKS[i + 1][1])
    for i in range(len(BLOCKS) - 1)
    if BLOCKS[i][0] == "python" and BLOCKS[i + 1][0] == "text"
]
PUBLIC = re.findall(r"^def (\w+)\(", (PYTHON_DIR / "pyrmathexpmath/__init__.pyi").read_text(), re.M)


@pytest.mark.parametrize("code,expected", PAIRS)
def test_example_runs_and_prints_the_documented_output(
    tmp_path: Path, code: str, expected: str
) -> None:
    """Run each example block and compare its output with the block after it."""
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    assert out.getvalue() == expected


def test_every_function_has_one_example_and_a_section() -> None:
    """Check that each public function has a section with the fixed fields."""
    names = [n for n in PUBLIC if not n.endswith("_f32")]
    assert len(PAIRS) >= len(names)
    for name in names:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^### |^## )", README, re.M | re.S)
        assert match, name
        for field in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{field}:**" in match.group(1), (name, field)
        assert f"`{name}_f32`" in match.group(1)


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Check the readme key, the description length, keywords and the project URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        assert project["urls"][key].startswith("https://github.com/ricemath/ricemath-expmath")


def test_every_link_is_absolute_or_in_page() -> None:
    """Check that every link target starts with https or is a # link."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    assert targets
    assert all(t.startswith(("https://", "#")) for t in targets)
    for anchor in (t[1:] for t in targets if t.startswith("#")):
        assert re.search(rf"^### `{anchor}`$", README, re.M), anchor


def test_first_line_and_sections() -> None:
    """Check the first line, the section order and the install command."""
    assert README.splitlines()[0] == "# pyrmathexpmath"
    assert re.findall(r"^## (.*)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathexpmath" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_no_repository_work_text() -> None:
    """Check that no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert banned not in README
