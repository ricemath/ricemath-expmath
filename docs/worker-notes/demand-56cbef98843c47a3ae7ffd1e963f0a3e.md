Plan: port src/rational.rs to ada/src/ricemath_expmath-rational.ad[sb] (generic over Real, 128-bit Wide ints, error values).
Tests: ada/tests/rational_cases (fixture replay f64/f32 for best_rational, rational_within; ports of tests/rational.rs and tests/farey.rs).
Register the suite in ada/tests/check_api.adb. Row: EXPMATH-ADA-8-RATIONAL.
