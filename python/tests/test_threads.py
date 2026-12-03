"""Concurrent calls give the serial bits, error classes, status and name."""

import struct
from concurrent.futures import ThreadPoolExecutor

import ricemath_expmath as rm
from test_part2 import flatten
from test_replay import FUNCTIONS, Row, read_rows

# The C library has no state. Each call makes its own detail struct and its own
# buffers, and ctypes releases the interpreter lock during the C call, so
# threads need no lock and the calls really overlap.


def arguments(row: Row) -> tuple:
    """Build the Python arguments of one R line, as the replay does."""
    layout = tuple(FUNCTIONS.values())[row.number]
    decoded = [
        struct.unpack("<" + layout.inputs[min(j, len(layout.inputs) - 1)], bytes.fromhex(h)[::-1])[
            0
        ]
        for j, h in enumerate(row.inputs)
    ]
    return tuple(layout.prepare(decoded))


def run(row: Row) -> tuple:
    """Call the function on fresh buffers; return the value or the error identity."""
    name = tuple(FUNCTIONS)[row.number] + ("_f32" if row.precision == "f32" else "")
    args = arguments(row)
    try:
        result = getattr(rm, name)(*args)
    except rm.ExpmathError as error:
        return ("error", type(error), error.status, error.name)
    buffers = [flatten(a) for a in args if isinstance(a, list)]
    return ("ok", flatten(result), buffers)


def test_threads_equal_serial() -> None:
    """Given 8 threads, when every row runs 4 times, then each equals the serial run."""
    rows, _ = read_rows()
    serial = [run(row) for row in rows]
    work = [(i, row) for _ in range(4) for i, row in enumerate(rows)]
    with ThreadPoolExecutor(max_workers=8) as pool:
        results = list(pool.map(lambda item: run(item[1]), work))
    for (i, row), result in zip(work, results, strict=True):
        assert result == serial[i], f"{row.precision} {row.label}"
