"""Check python/README.md, the PyPI page of the package: example, links and banned text."""

import ast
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


@pytest.mark.parametrize(
    ("code", "expected"),
    [
        pytest.param(code, blocks[i + 1], id=f"example-{i}")
        for blocks in [FENCE.findall(README)]
        for i, (kind, code) in enumerate(blocks)
        if kind == "python"
    ],
)
def test_example_runs_and_prints_the_documented_output(
    code: str, expected: tuple[str, str], tmp_path: Path
) -> None:
    """Given each example, when it runs alone, then its printed output matches the page."""
    assert expected[0] == "text"
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    assert out.getvalue() == expected[1]


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Check the readme key, the description length and the project URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert isinstance(project["readme"], str)
    assert len(project["description"]) <= 120
    base = "https://github.com/ricemath/ricemath-expmath"
    for key, suffix in {
        "Homepage": "",
        "Documentation": "/blob/main/docs/python.md",
        "Repository": "",
        "Issues": "/issues",
        "Changelog": "/blob/main/CHANGELOG.md",
    }.items():
        assert project["urls"][key] == base + suffix
    assert {"fractions", "number-theory", "approximation"} <= set(project["keywords"])
    for version in ("3.11", "3.12", "3.13", "3.14"):
        assert f"Programming Language :: Python :: {version}" in project["classifiers"]
    assert not any(item.startswith("License ::") for item in project["classifiers"])


def test_every_link_is_absolute() -> None:
    """Check that every link target starts with https."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    assert targets
    assert all(target.startswith(("https://", "#")) for target in targets)
    anchors = {
        re.sub(r"[^\w -]", "", heading.lower()).replace(" ", "-")
        for heading in re.findall(r"^#{1,6} (.*)$", README, re.MULTILINE)
    }
    assert all(target[1:] in anchors for target in targets if target.startswith("#"))


def test_first_line_and_sections() -> None:
    """Check the first line, the section order and the install command."""
    assert README.splitlines()[0] == "# pyrmathexpmath"
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    assert headings == [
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


def test_no_repository_work_text() -> None:
    """Check that no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in README


def test_every_function_has_a_complete_section() -> None:
    """Given the public stubs, when sections are read, then each family has a full contract."""
    tree = ast.parse((PYTHON_DIR / "pyrmathexpmath/__init__.pyi").read_text())
    sections = dict(
        re.findall(r"^### `(\w+)`\n(.*?)(?=^### |^## |\Z)", README, re.MULTILINE | re.DOTALL)
    )
    functions = [node for node in tree.body if isinstance(node, ast.FunctionDef)]
    assert set(sections) == {node.name for node in functions if not node.name.endswith("_f32")}
    shared = (PYTHON_DIR.parent / "docs/pages/functions.md").read_text()
    for node in functions:
        section = sections[node.name.removesuffix("_f32")]
        signature = ast.unparse(node).split(":\n")[0].removeprefix("def ")
        assert signature in section, node.name
        assert f"](#{node.name.removesuffix('_f32')})" in README
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in section, (node.name, label)
        assert "| Name | Type | Unit | Meaning | Limits |" in section
        rows = re.findall(
            r"^\| `(\w+)` \| `(.*?)` \| None \| (.*?) \| (.*?) \|$", section, re.MULTILINE
        )
        assert [(name, kind) for name, kind, _, _ in rows] == [
            (arg.arg, ast.unparse(arg.annotation)) for arg in node.args.args
        ]
        assert all(meaning and limits for _, _, meaning, limits in rows)
        assert "```python\n" in section
        match = re.search(rf"^### {node.name}\n\*\*In plain words:\*\* (.*)$", shared, re.MULTILINE)
        if match:
            assert match[1] in section


def test_page_footer_and_release_notes() -> None:
    """Given the user page, then the shared footer ends it and the Python release is named."""
    assert README.rstrip().endswith("<!-- user-page -->")
    assert "**Languages:**" in README.splitlines()[2]
    page_check = runpy.run_path(str(PYTHON_DIR.parent / "tools/check_pages.py"))
    assert README.splitlines()[2] == page_check["LANGS"]
    assert README.rstrip().endswith(page_check["FOOTER"] + "\n\n<!-- user-page -->")
    for banned in page_check["BANNED"]:
        assert banned not in README
    assert "justanyone.com" in README
    assert "Copyright (c) 2026 Kevin J. Rice" in README
    assert "0.1.2 (2026-12-14)" in README
    assert "0.1.1 (2026-12-11)" in README
    assert "Not in this language: constant, constant_dd" in README
