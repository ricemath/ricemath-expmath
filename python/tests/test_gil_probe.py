"""The compiled module says gil_used = false: the import does not turn the lock on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).resolve().parent / "gil_probe.py"


def compare(state: tuple[bool, bool], *, free_threaded: bool) -> str | None:
    """Return an error text for a pair of values that breaks the rule, or None."""
    before, after = state
    if free_threaded and (before or after):
        return "the import turned the lock on in a free-threaded Python"
    if before != after:
        return "the import changed the state of the lock"
    return None


def test_import_keeps_gil_state() -> None:
    """A fresh process reads the same state before and after the import."""
    here = str(Path(sys.executable).parent)
    env = os.environ | {
        "PYTHONPATH": str(PROBE.parent.parent),
        "PATH": here + os.pathsep + os.environ.get("PATH", ""),
    }
    done = subprocess.run(
        ["/usr/bin/env", "python3", "gil_probe.py"],
        capture_output=True,
        text=True,
        check=True,
        env=env,
        cwd=PROBE.parent,
    )
    before, after = json.loads(done.stdout)
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare((before, after), free_threaded=free) is None
    if free:
        assert before is False
        assert after is False


def test_compare_finds_wrong_pairs() -> None:
    """The compare function rejects a changed state and a lock in a free-threaded Python."""
    assert compare((False, True), free_threaded=False) is not None
    assert compare((True, False), free_threaded=False) is not None
    assert compare((False, True), free_threaded=True) is not None
    assert compare((True, True), free_threaded=True) is not None
    assert compare((True, True), free_threaded=False) is None
    assert compare((False, False), free_threaded=True) is None
