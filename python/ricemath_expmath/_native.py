"""Load the repository C library using its generated header as the ABI manifest."""

import ctypes as ct
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TYPES = dict(
    zip(
        ["int32_t", "int64_t", "uint32_t", "uint64_t", "size_t", "double", "float"],
        [ct.c_int32, ct.c_int64, ct.c_uint32, ct.c_uint64, ct.c_size_t, ct.c_double, ct.c_float],
        strict=True,
    )
)


class LibraryNotFoundError(OSError):
    """The requested library or the repository release library could not be loaded."""


class Detail(ct.Structure):
    """Caller-owned C error detail; numeric fields are presently always unset."""

    _fields_ = [
        (n, TYPES[t])
        for n, t in zip(
            ["code", "set", "expected", "found", "index", "expected_value", "found_value"],
            ["int32_t", "uint32_t", "uint64_t", "uint64_t", "uint64_t", "double", "double"],
            strict=True,
        )
    ] + [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]


# The generator preserves Rust export order; declarations include outputs and detail last.
PROTOTYPES = tuple(
    re.findall(
        r"(\w+) rm_expmath_(\w+)\(([^;]+)\);",
        (ROOT / "capi/include/ricemath_expmath.h").read_text(),
    )
)
FIXED = {
    "error_kind": (ct.c_int32, [ct.c_int32]),
    "error_kind_name": (ct.c_char_p, [ct.c_int32]),
    "version": (ct.c_char_p, []),
}


def argument(declaration: str) -> tuple[str, type, bool]:
    """Resolve one generated C argument into its name, ctypes type and mutability."""
    kind, name = declaration.replace("const ", "").replace("*", " *").rsplit(" ", 1)
    scalar = Detail if kind.strip() == "rm_expmath_error_detail" else TYPES[kind.strip()]
    return (
        name.lstrip("*"),
        ct.POINTER(scalar) if name.startswith("*") else scalar,
        not declaration.startswith("const "),
    )


def load() -> ct.CDLL:
    """Load the override or release build; report both paths on failure."""
    extension = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    fallback = ROOT / "target/release" / f"libricemath_expmath_capi.{extension}"
    explicit = os.environ.get("RICEMATH_EXPMATH_LIB", str(fallback))
    try:
        library = ct.CDLL(explicit)
    except OSError as error:
        message = f"RICEMATH_EXPMATH_LIB={explicit}; repository library={fallback}"
        raise LibraryNotFoundError(message) from error
    for _, name, params in PROTOTYPES:
        function = getattr(library, "rm_expmath_" + name)
        function.restype = ct.c_int32
        function.argtypes = [argument(p)[1] for p in params.split(", ")]
    for name, (result, args) in FIXED.items():
        function = getattr(library, "rm_expmath_" + name)
        function.restype, function.argtypes = result, args
    return library


LIB = load()
