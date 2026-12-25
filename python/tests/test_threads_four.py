"""Four threads give the bits of one thread; importing the module keeps the GIL state."""

import sys
from concurrent.futures import ThreadPoolExecutor
from importlib import import_module

# The GIL state before the first import of the package (the imports below come after this line).
_CHECK = getattr(sys, "_is_gil_enabled", None)
GIL_BEFORE = _CHECK() if _CHECK else None
replay = import_module("test_replay")
threads = import_module("test_threads")


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result equals the serial run."""
    rows, _ = replay.read_rows()
    serial = [threads.run(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(threads.run, rows))
    for row, expected, result in zip(rows, serial, results, strict=True):
        assert result == expected, f"{row.precision} {row.label}"


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL off before the import, when the package is imported, then it stays off."""
    if GIL_BEFORE is not False:
        return
    assert _CHECK is not None
    assert _CHECK() is False
