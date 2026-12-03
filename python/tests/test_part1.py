"""Part-one binding contract, replayed against native Rust bit patterns."""

import inspect

import ricemath_expmath as rm


def test_public_signatures():
    """Given the package, exported functions retain Rust parameter names."""
    assert tuple(inspect.signature(rm.cf_terms).parameters) == ("x", "terms")
