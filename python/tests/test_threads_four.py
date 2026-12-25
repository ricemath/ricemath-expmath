"""Four threads give the bits of one thread; importing the module keeps the GIL state."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import run


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result equals the serial run."""
    rows, _ = read_rows()
    serial = [run(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(run, rows))
    for row, expected, result in zip(rows, serial, results, strict=True):
        assert result == expected, f"{row.precision} {row.label}"


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL that is off before the import, when the package is imported, then it stays off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathexpmath\n"
        "after = check() if check else None\n"
        "assert before is not False or after is False, (before, after)\n"
    )
    subprocess.run([sys.executable, "-c", code], check=True)
