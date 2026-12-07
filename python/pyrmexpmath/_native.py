"""Load the repository C library using its generated header as the ABI manifest."""

import ctypes as ct
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# An installed wheel carries the library and its header in _lib/ next to this file.
PACKAGED = Path(__file__).resolve().parent / "_lib"
_PACKAGED_HEADER = PACKAGED / "ricemath_expmath.h"
HEADER = (
    _PACKAGED_HEADER
    if _PACKAGED_HEADER.is_file()
    else ROOT / "capi/include/ricemath_expmath.h"
).read_text()


class LibraryNotFoundError(OSError):
    """The override, packaged or repository release library could not be loaded."""


class Detail(ct.Structure):
    """Caller-owned C error detail; numeric fields are presently always unset."""

    _fields_ = [
        (name, getattr(ct, "c_" + kind.removesuffix("_t")))
        for kind, name in re.findall(r"^    (\w+) (\w+);", HEADER, re.MULTILINE)
    ] + [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]


# The generated header preserves export order, with outputs and detail last.
PROTOTYPES = tuple(
    re.findall(r"^(int32_t |const char \*)rm_expmath_(\w+)\(([^;]+)\);", HEADER, re.MULTILINE)
)


def argument(declaration: str) -> tuple[str, type, bool]:
    """Resolve one generated C argument into its name, ctypes type and mutability."""
    kind, name = declaration.replace("const ", "").replace("*", " *").rsplit(" ", 1)
    scalar = (
        Detail
        if kind.strip() == "rm_expmath_error_detail"
        else getattr(
            ct, "c_" + kind.strip().replace("int32_t", "int32").replace("int64_t", "int64")
        )
    )
    return (
        name.lstrip("*"),
        ct.POINTER(scalar) if name.startswith("*") else scalar,
        not declaration.startswith("const "),
    )


def load() -> ct.CDLL:
    """Load the override, else the packaged, else the release build; name all three on failure."""
    name = {
        "darwin": "libricemath_expmath_capi.dylib",
        "win32": "ricemath_expmath_capi.dll",
    }.get(sys.platform, "libricemath_expmath_capi.so")
    packaged = PACKAGED / name
    fallback = ROOT / "target/release" / name
    explicit = os.environ.get("RICEMATH_EXPMATH_LIB")
    # An explicit override is used alone, so a wrong override never loads another library.
    candidates = [explicit] if explicit else [str(packaged), str(fallback)]
    library, failure = None, None
    for candidate in candidates:
        try:
            library = ct.CDLL(candidate)
            break
        except OSError as error:
            failure = error
    if library is None:
        message = (
            f"RICEMATH_EXPMATH_LIB={explicit or '(unset)'}; packaged library={packaged}; "
            f"repository library={fallback}"
        )
        raise LibraryNotFoundError(message) from failure
    for result, name, params in PROTOTYPES:
        function = getattr(library, "rm_expmath_" + name)
        function.restype = ct.c_int32 if result.startswith("int32_t") else ct.c_char_p
        function.argtypes = [] if params == "void" else [argument(p)[1] for p in params.split(", ")]
    return library


LIB = load()
