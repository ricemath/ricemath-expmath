"""Load the repository C library using its generated header as the ABI manifest."""

import ctypes as ct
import importlib.util
import os
import re
import sys
from pathlib import Path

from ._notfound import LibraryNotFoundError

ROOT = Path(__file__).resolve().parents[2]
# An installed wheel carries the library and its header in _lib/ next to this file.
PACKAGED = Path(__file__).resolve().parent / "_lib"
_PACKAGED_HEADER = PACKAGED / "ricemath_expmath.h"
# A source-package install has no _lib/: it keeps a copy of the header next to this file (the gate
# checks that the copy equals capi/include/ricemath_expmath.h).
_COPIED_HEADER = Path(__file__).resolve().parent / "ricemath_expmath.h"
HEADER = next(
    path
    for path in (_PACKAGED_HEADER, _COPIED_HEADER, ROOT / "capi/include/ricemath_expmath.h")
    if path.is_file()
).read_text()


class Detail(ct.Structure):
    """Caller-owned C error detail; numeric fields are presently always unset."""

    _fields_ = [
        (name, getattr(ct, "c_" + kind.removesuffix("_t")))
        for kind, name in re.findall(
            r"^    (\w+) (\w+);",
            HEADER.split("typedef struct rm_expmath_error_detail {", 1)[1].split("}", 1)[0],
            re.MULTILINE,
        )
    ] + [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]


class Ratio(ct.Structure):
    """The C ABI's caller-owned signed fraction."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


# The generated header preserves export order, with outputs and detail last.
PROTOTYPES = tuple(
    (result, name, args)
    for result, name, args in re.findall(
        r"^(int32_t |const char \*)rm_expmath_(\w+)\(([^;]+)\);", HEADER, re.MULTILINE
    )
)


def argument(declaration: str) -> tuple[str, type, bool]:
    """Resolve one generated C argument into its name, ctypes type and mutability."""
    kind, name = declaration.replace("const ", "").replace("*", " *").rsplit(" ", 1)
    scalar = (
        Ratio
        if kind.strip() == "rm_ratio"
        else Detail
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


def module_file() -> str | None:
    """Find the file of the pyo3 module without importing it; None when there is none."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return spec.origin if spec is not None else None


def load() -> ct.CDLL:
    """Load the override, else the packaged, else the release build, else the module file."""
    name = {
        "darwin": "libricemath_expmath_capi.dylib",
        "win32": "ricemath_expmath_capi.dll",
    }.get(sys.platform, "libricemath_expmath_capi.so")
    packaged = PACKAGED / name
    fallback = ROOT / "target/release" / name
    explicit = os.environ.get("RICEMATH_EXPMATH_LIB")
    # An explicit override is used alone, so a wrong override never loads another library.
    module = module_file()
    candidates = [explicit] if explicit else [str(packaged), str(fallback)]
    if module and not explicit:
        candidates.append(module)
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
            f"repository library={fallback}; pyo3 module file={module or '(not found)'}"
        )
        raise LibraryNotFoundError(message) from failure
    for result, name, params in PROTOTYPES:
        function = getattr(library, "rm_expmath_" + name)
        function.restype = ct.c_int32 if result.startswith("int32_t") else ct.c_char_p
        function.argtypes = [] if params == "void" else [argument(p)[1] for p in params.split(", ")]
    return library


LIB = load()
