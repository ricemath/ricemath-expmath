"""Test the maturin wheel: pyo3 in use, replay, ctypes fallback, workflow, docs and gate."""

import json
import os
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

import pyrmathexpmath as rm
import pytest
import test_replay

ROOT = Path(__file__).resolve().parents[2]
PLATFORMS = {
    "linux-x86_64",
    "linux-aarch64",
    "linux-i686",
    "musllinux-x86_64",
    "musllinux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
}
CTYPES_FILES = {
    "__init__.py",
    "_errors.py",
    "_functions.py",
    "_native.py",
    "_notfound.py",
    "_dispatch.py",
    "_forms.py",
}
installed = pytest.mark.skipif(
    "site-packages" not in rm.__file__, reason="runs against the installed wheel only"
)


@installed
def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathexpmath is imported, then _native_pyo3 is in use."""
    native = sys.modules["pyrmathexpmath._native_pyo3"]
    assert vars(rm)["_BACKEND"] == "pyo3"
    assert vars(rm)["_layer"] is native
    assert Path(str(native.__file__)).name.startswith("_native_pyo3.")
    assert vars(rm.cf_terms)["__wrapped__"] is native.cf_terms
    assert rm.ExpmathError is native.ExpmathError
    # Other test modules can load ctypes during collection; isolate the plain import.
    subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys, pyrmathexpmath as rm; "
                "assert rm._BACKEND == 'pyo3'; rm.best_rational(2.75, 100); "
                "assert 'pyrmathexpmath._native' not in sys.modules"
            ),
        ],
        check=True,
        capture_output=True,
        timeout=10,
    )


@installed
def test_replay_through_pyo3_has_equal_bits() -> None:
    """Given the installed wheel, when the fixture replay runs, then every f64/f32 line passes."""
    for name in test_replay.FUNCTIONS:
        for suffix in ("", "_f32"):
            assert getattr(rm, name + suffix).__wrapped__ is getattr(
                vars(rm)["_layer"], name + suffix
            )
    rows, _ = test_replay.read_rows()
    assert {row.precision for row in rows} == {"f64", "f32"}
    test_replay.test_fixture_rows_replay()


def test_import_falls_back_to_the_ctypes_layer() -> None:
    """Given a blocked _native_pyo3 import, when pyrmathexpmath is imported, then ctypes is used."""
    library = ROOT / "target/release/libricemath_expmath_capi.so"
    if not library.is_file():
        pytest.skip("needs the C library of target/release")
    env = os.environ | {
        "PYTHONPATH": str(ROOT / "python"),
        "RICEMATH_EXPMATH_LIB": str(library),
    }
    out = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import importlib.abc, json, sys\n"
                "class Block(importlib.abc.MetaPathFinder):\n"
                "    def find_spec(self, name, path, target=None):\n"
                "        if name == 'pyrmathexpmath._native_pyo3':\n"
                "            raise ImportError(name)\n"
                "sys.meta_path.insert(0, Block())\n"
                "import pyrmathexpmath as rm\n"
                "print(json.dumps([rm._BACKEND, sorted(rm.__all__),"
                " 'pyrmathexpmath._native_pyo3' in sys.modules]))\n"
            ),
        ],
        env=env,
        check=True,
        capture_output=True,
        text=True,
        timeout=50,
    ).stdout
    backend, names, loaded = json.loads(out)
    assert backend == "ctypes"
    assert not loaded
    assert set(names) == set(vars(rm)["__all__"])
    stub = (ROOT / "python/pyrmathexpmath/__init__.pyi").read_text(encoding="utf-8")
    assert set(re.findall(r"^def (\w+)\(", stub, re.MULTILINE)) <= set(names)


def test_wheel_holds_both_layers() -> None:
    """Given pyproject.toml and the built wheel, then maturin/pyo3/abi3 and both layers are in."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    assert project["build-system"]["build-backend"] == "maturin"
    maturin = project["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathexpmath._native_pyo3"
    crate = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    assert crate["features"]["default"] == ["abi3"]
    assert crate["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert crate["features"]["free-threaded"] == []
    wheels = sorted((ROOT / "target/wheels").glob("pyrmathexpmath-*-abi3-*.whl"))
    if not wheels:
        pytest.skip("no built wheel in target/wheels")
    names = {Path(n).name for n in zipfile.ZipFile(wheels[-1]).namelist() if "/" in n}
    assert any(re.fullmatch(r"_native_pyo3\.(abi3\.so|pyd)", name) for name in names)
    assert names >= CTYPES_FILES


def test_wheel_workflow_builds_without_publishing() -> None:
    """Given wheels.yml, when it is read, then the maturin module builds all platforms.

    The only upload is the publish job's trusted publishing step.
    """
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    assert "python -m maturin build --release --locked" in text
    assert set(re.findall(r"name: ([\w-]+), os:", text)) == PLATFORMS
    assert "secrets" not in text
    lowered = text.lower()
    assert not re.search(r"twine|maturin publish|command: publish|upload-release", lowered)
    assert text.count("pypa/gh-action-pypi-publish@") == 1
    assert "  publish:" in text


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, then it names the compiled pyo3 module and the overhead note."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    assert "pyrmathexpmath._native_pyo3" in text
    assert re.search(r"call overhead", text, re.IGNORECASE)
    assert "ctypes" in text


def test_gate_wheel_step_is_not_skipped() -> None:
    """Given tools/gate.sh, then the wheel step builds with maturin and never prints SKIPPED."""
    gate = (ROOT / "tools/gate.sh").read_text(encoding="utf-8")
    step = gate.split('step "Python: wheel', 1)[1].split("\nstep ", 1)[0]
    assert "SKIPPED" not in step
    assert "maturin build" in step
    assert "test_pyo3_wheel.py" in step
