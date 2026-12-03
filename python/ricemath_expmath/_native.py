"""Load the C ABI and declare every prototype in C export order."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the explicit library nor the repository library could be loaded."""


class Detail(ct.Structure):
    """Caller-owned mirror of rm_expmath_error_detail."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


PROTOTYPES = (
    ("constant", "c:i32 out:num_out"),
    ("constant_f32", "c:i32 out:num_out"),
    ("constant_dd", "c:i32 out_hi:num_out out_lo:num_out"),
    ("cf_terms", "x:num terms:i64_out terms_len:size out_n:size_out out_complete:i32_out"),
    ("cf_terms_f32", "x:num terms:i64_out terms_len:size out_n:size_out out_complete:i32_out"),
    ("convergents", "terms:i64_in terms_len:size p:i64_out p_len:size q:i64_out q_len:size"),
    ("cf_value", "terms:i64_in terms_len:size out:num_out"),
    ("cf_value_f32", "terms:i64_in terms_len:size out:num_out"),
    ("best_rational", "x:num max_den:u32 out_p:i64_out out_q:u32_out"),
    ("best_rational_f32", "x:num max_den:u32 out_p:i64_out out_q:u32_out"),
    ("rational_within", "x:num tol:num out_p:i64_out out_q:u32_out"),
    ("rational_within_f32", "x:num tol:num out_p:i64_out out_q:u32_out"),
    ("sqrt_cf", "n:u64 terms:u64_out terms_len:size out_a0:u64_out out_period:size_out"),
    ("pell", "n:u64 out_x:u64_out out_y:u64_out"),
    (
        "pade",
        (
            "c:num_in c_len:size num:num_out num_len:size den:num_out den_len:size "
            "work:num_out work_len:size"
        ),
    ),
    (
        "pade_f32",
        (
            "c:num_in c_len:size num:num_out num_len:size den:num_out den_len:size "
            "work:num_out work_len:size"
        ),
    ),
    ("pade_eval", "num:num_in num_len:size den:num_in den_len:size x:num out:num_out"),
    ("pade_eval_f32", "num:num_in num_len:size den:num_in den_len:size x:num out:num_out"),
    ("pslq", "x:num_in x_len:size max_coeff:i64 max_iter:u32 rel:i64_out rel_len:size out:u32_out"),
    (
        "pslq_f32",
        "x:num_in x_len:size max_coeff:i64 max_iter:u32 rel:i64_out rel_len:size out:u32_out",
    ),
    ("lll_reduce", "basis:i64_out basis_len:size dim:size out:u32_out"),
    ("find_poly", "x:num max_coeff:i64 max_iter:u32 coeffs:i64_out coeffs_len:size"),
    ("find_poly_f32", "x:num max_coeff:i64 max_iter:u32 coeffs:i64_out coeffs_len:size"),
    (
        "identify_linear",
        (
            "x:num basis:num_in basis_len:size max_coeff:i64 max_iter:u32 "
            "coeffs:i64_out coeffs_len:size"
        ),
    ),
    (
        "identify_linear_f32",
        (
            "x:num basis:num_in basis_len:size max_coeff:i64 max_iter:u32 "
            "coeffs:i64_out coeffs_len:size"
        ),
    ),
    ("series_reciprocal", "f:num_in f_len:size out:num_out out_len:size"),
    ("series_reciprocal_f32", "f:num_in f_len:size out:num_out out_len:size"),
    ("series_exp", "f:num_in f_len:size out:num_out out_len:size"),
    ("series_exp_f32", "f:num_in f_len:size out:num_out out_len:size"),
    ("series_log", "f:num_in f_len:size out:num_out out_len:size"),
    ("series_log_f32", "f:num_in f_len:size out:num_out out_len:size"),
    ("hermite_normal_form", "a:i64_out a_len:size cols:size out:size_out"),
    ("hermite_normal_form_f32", "a:i64_out a_len:size cols:size out:size_out"),
    ("smith_normal_form", "a:i64_out a_len:size cols:size diag:i64_out diag_len:size out:size_out"),
    (
        "smith_normal_form_f32",
        "a:i64_out a_len:size cols:size diag:i64_out diag_len:size out:size_out",
    ),
    ("integer_kernel", "a:i64_in a_len:size cols:size kernel:i64_out kernel_len:size out:size_out"),
    (
        "integer_kernel_f32",
        "a:i64_in a_len:size cols:size kernel:i64_out kernel_len:size out:size_out",
    ),
    ("solve_integer", "a:i64_in a_len:size cols:size b:i64_in b_len:size x:i64_out x_len:size"),
    ("solve_integer_f32", "a:i64_in a_len:size cols:size b:i64_in b_len:size x:i64_out x_len:size"),
)
FIXED = {
    "error_kind": (ct.c_int32, [ct.c_int32]),
    "error_kind_name": (ct.c_char_p, [ct.c_int32]),
    "version": (ct.c_char_p, []),
}
TYPES = {
    "i32": ct.c_int32,
    "i64": ct.c_int64,
    "u32": ct.c_uint32,
    "u64": ct.c_uint64,
    "size": ct.c_size_t,
}


def kind_type(kind: str, suffix: str) -> type:
    """Resolve a declaration token at the selected precision."""
    base = kind.removesuffix("_in").removesuffix("_out")
    scalar = (
        (ct.c_float if suffix.endswith("_f32") else ct.c_double) if base == "num" else TYPES[base]
    )
    return ct.POINTER(scalar) if kind.endswith(("_in", "_out")) else scalar


def load() -> ct.CDLL:
    """Load the explicit path, or the repository release build; declare the ABI."""
    extension = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    fallback = (
        Path(__file__).resolve().parents[2]
        / "target/release"
        / f"libricemath_expmath_capi.{extension}"
    )
    explicit = os.environ.get("RICEMATH_EXPMATH_LIB")
    try:
        library = ct.CDLL(explicit if explicit is not None else str(fallback))
    except OSError as error:
        message = f"RICEMATH_EXPMATH_LIB={explicit!r}; repository library={fallback}: {error}"
        raise LibraryNotFoundError(message) from error
    for name, params in PROTOTYPES:
        function = getattr(library, "rm_expmath_" + name)
        function.restype = ct.c_int32
        function.argtypes = [kind_type(p.split(":")[1], name) for p in params.split()] + [
            ct.POINTER(Detail)
        ]
    for name, (result, args) in FIXED.items():
        function = getattr(library, "rm_expmath_" + name)
        function.restype, function.argtypes = result, args
    return library


LIB = load()
