"""Check the documents that the PyPI page of the package links to."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-expmath/blob/main/"
DOCS = ("docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md")
BLOCK = re.compile(r"^```python\n(.*?)^```", re.DOTALL | re.MULTILINE)


def text_of(name: str) -> str:
    """Read one repository file."""
    return (ROOT / name).read_text(encoding="utf-8")


def blocks() -> list:
    """Collect the Python blocks that must run."""
    return [
        pytest.param(code, id=f"{Path(name).stem}-{number}")
        for name in (DOCS[0], DOCS[2])
        for number, code in enumerate(BLOCK.findall(text_of(name)))
        if code.splitlines()[0] != "# not run"
    ]


@pytest.mark.parametrize("name", DOCS)
def test_document_has_a_title_and_good_links(name: str) -> None:
    """Given a document, then it starts with a title and each relative link has a file."""
    text = text_of(name)
    assert text.startswith("# ")
    for target in re.findall(r"\]\(([^)]*)\)", text):
        if not target.startswith(("https://", "#")):
            assert ((ROOT / name).parent / target.split("#")[0]).is_file(), target
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in text


def test_project_urls_and_readme_links() -> None:
    """Given pyproject.toml and the readme, then both link the three documents."""
    urls = tomllib.loads(text_of("python/pyproject.toml"))["project"]["urls"]
    wanted: dict[str, str] = dict(zip(("Install", "Wheels", "Python notes"), DOCS, strict=True))
    wanted["Changelog"] = "CHANGELOG.md"
    for key, name in wanted.items():
        assert urls[key] == BASE + name
    readme = text_of("python/README.md")
    for name in DOCS:
        assert f"]({BASE}{name})" in readme


def test_install_guide_has_the_required_instructions() -> None:
    """Given the install guide, then it has the install, build and library instructions."""
    text = text_of(DOCS[0])
    for needed in (
        "pip install pyrmathexpmath",
        ">=3.11",
        "On Linux and macOS",
        "On Windows",
        "maturin build --quiet --release --offline --locked -j 2 -o ../target/wheels",
        "RICEMATH_EXPMATH_LIB",
        "LibraryNotFoundError",
    ):
        assert needed in text


def test_wheel_table_matches_the_workflow() -> None:
    """Given wheels.yml, then the table has one row for each platform that it builds."""
    built = re.findall(r"\{ name: (\w+)-(\w+),", text_of(".github/workflows/wheels.yml"))
    rows = [line for line in text_of(DOCS[1]).splitlines() if "`cp311-abi3`" in line]
    assert len(rows) == len(built) > 0
    systems = {"linux": "Linux", "musllinux": "Linux", "macos": "macOS", "windows": "Windows"}
    for system, cpu in built:
        assert any(systems[system] in row and cpu in row for row in rows), (system, cpu)


@pytest.mark.parametrize("code", blocks())
def test_python_block_runs(code: str, tmp_path: Path) -> None:
    """Given a Python block of a document, when it runs, then it raises no error."""
    script = tmp_path / "block.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script))
