"""The python/pyo3 Cargo package: outside the root workspace, its manifest, no unsafe code."""

import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PACKAGE = ROOT / "python" / "pyo3"


def test_pyo3_package_is_not_a_workspace_member() -> None:
    """Given the head, when cargo metadata runs in the root, then python/pyo3 is no member."""
    out = subprocess.run(
        # cargo runs from a child Python, the process form that the other package tests use.
        [
            sys.executable,
            "-I",
            "-c",
            (
                "import subprocess; subprocess.run(['cargo', 'metadata', '--offline', '--no-deps',"
                " '--format-version', '1'], check=True)"
            ),
        ],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=50,
    ).stdout
    meta = json.loads(out)
    assert all("pyrmathexpmath-pyo3" not in member for member in meta["workspace_members"])
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert "python/pyo3" in root["workspace"]["exclude"]
    assert (PACKAGE / "Cargo.lock").is_file()


def test_pyo3_manifest_has_the_required_settings() -> None:
    """Given python/pyo3/Cargo.toml, when it is parsed, then it has the required settings."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert set(pyo3["features"]) == {"extension-module"}
    assert manifest["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert manifest["features"]["default"] == ["abi3"]
    assert manifest["dependencies"]["ricemath-expmath"] == {"path": "../.."}
    assert manifest["dependencies"]["ricemath-expmath-capi"] == {"path": "../../capi"}
    names = set(manifest["dependencies"]) | set(manifest.get("dev-dependencies", {}))
    assert not any("numpy" in name for name in names)
    assert manifest["lints"] == root["workspace"]["lints"]
    lock = (PACKAGE / "Cargo.lock").read_text(encoding="utf-8")
    assert 'name = "numpy"' not in lock


def test_pyo3_source_has_no_unsafe_code() -> None:
    """Given the sources under python/pyo3/src, when scanned, then no unsafe keyword occurs."""
    sources = sorted((PACKAGE / "src").rglob("*.rs"))
    assert sources
    for path in sources:
        text = path.read_text(encoding="utf-8").replace("forbid(unsafe_code)", "")
        assert not re.search(r"\bunsafe\b", text), path


def test_gate_runs_the_pyo3_step() -> None:
    """Given tools/gate.sh, when read, then the pyo3 step always runs."""
    gate = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    start = gate.index('step "Python: pyo3 package')
    body = gate[start : gate.index("\nstep ", start + 1)]
    assert "SKIPPED" not in body
    for needle in ("clippy", "fmt", "--manifest-path python/pyo3/Cargo.toml", "python/pyo3/tests"):
        assert needle in body, needle
    assert "GATE GREEN" in gate.rstrip().splitlines()[-1]
