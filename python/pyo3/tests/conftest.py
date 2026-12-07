"""Find pyrmexpmath._native_pyo3 in the build folder named by RICEMATH_EXPMATH_PYO3_DIR."""

import os

import pyrmexpmath

if os.environ.get("RICEMATH_EXPMATH_PYO3_DIR"):
    pyrmexpmath.__path__.append(os.environ["RICEMATH_EXPMATH_PYO3_DIR"])
