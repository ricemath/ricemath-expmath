//! Number forms retain the plain calls' results, outputs and input validation.

use ricemath_expmath::{
    Constant, Float, Fraction, best_rational, best_rational_ratio, cf_terms, cf_terms_ratio,
    constant_dd, constant_dd_f32, find_poly, find_poly_ratio, identify_linear,
    identify_linear_ratio, pade_eval, pade_eval_ratio, pslq, pslq_ratio, rational_within,
    rational_within_ratio,
};

#[test]
fn every_assigned_list_has_complete_form_decisions() {
    // Given each assigned list, when read, then every missing form has a reason and no cell is unknown.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("number-form lists are absent from the unpacked crate; skipping metadata check");
        return;
    }
    for module in [
        "constants",
        "contfrac",
        "identify",
        "lll",
        "pade",
        "pslq",
        "quadratic",
        "rational",
    ] {
        let text = std::fs::read_to_string(folder.join(format!("{module}.tsv")))
            .expect("read module's number forms");
        let mut rows = 0;
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            let [
                name,
                _,
                f32,
                uncertain,
                ratio,
                integer,
                formula,
                example,
                reason,
            ] = cells.as_slice()
            else {
                panic!("{module}: malformed row");
            };
            assert!(!cells.contains(&"?"), "{module}::{name}: incomplete row");
            if [f32, uncertain, ratio, integer].contains(&&"-") {
                assert!(!reason.is_empty(), "{module}::{name}: missing reason");
            }
            if *ratio != "-" || *f32 == "rounded" {
                assert!(!example.is_empty(), "{module}::{name}: missing example");
            }
            assert!(
                formula.is_empty(),
                "these algorithms have no single exact expression"
            );
            rows += 1;
        }
        assert!(rows > 0, "{module}: no rows");
    }
}

#[test]
fn uncertain_rest_functions_have_specific_reasons() {
    // Given the four remaining functions, when their lists are read, then each has an applicable reason.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("number-form lists are absent from the unpacked crate; skipping metadata check");
        return;
    }
    for (module, name, expected) in [
        (
            "contfrac",
            "cf_terms",
            "uncertain: discrete integer output has no propagated real uncertainty",
        ),
        (
            "pade",
            "pade_eval",
            "uncertain: list input, use Monte Carlo of the caller",
        ),
        (
            "rational",
            "best_rational",
            "uncertain: discrete integer output has no propagated real uncertainty",
        ),
        (
            "rational",
            "rational_within",
            "uncertain: discrete integer output has no propagated real uncertainty",
        ),
    ] {
        let text = std::fs::read_to_string(folder.join(format!("{module}.tsv")))
            .expect("read module's number forms");
        let cells: Vec<_> = text
            .lines()
            .find(|line| line.split('\t').next() == Some(name))
            .expect("function is listed")
            .split('\t')
            .collect();
        assert_eq!(cells.get(3), Some(&"-"), "{module}::{name}");
        assert_eq!(cells.last(), Some(&expected), "{module}::{name}");
    }
}

#[test]
fn ratio_examples_preserve_integer_output_buffers() {
    // Given exact ratio examples, when called, then return values and all integer outputs match.
    let (mut plain, mut ratio) = ([0; 4], [0; 4]);
    assert_eq!(
        cf_terms(2.75, &mut plain),
        cf_terms_ratio((11, 4), &mut ratio)
    );
    assert_eq!(plain, ratio);

    let (mut plain, mut ratio) = ([0; 2], [0; 2]);
    assert_eq!(
        find_poly(1.5, 100, 1000, &mut plain),
        find_poly_ratio((3, 2), 100, 1000, &mut ratio)
    );
    assert_eq!(plain, ratio);
    assert_eq!(
        identify_linear(1.5, &[1.0], 100, 1000, &mut plain),
        identify_linear_ratio((3, 2), &[1_i32], 100, 1000, &mut ratio, &mut [0.0; 1])
    );
    assert_eq!(plain, ratio);
    assert_eq!(
        pslq(&[1.0, 1.5], 100, 1000, &mut plain),
        pslq_ratio(&[(1, 1), (3, 2)], 100, 1000, &mut ratio, &mut [0.0; 2])
    );
    assert_eq!(plain, ratio);
}

#[test]
fn ratio_examples_and_integer_widths_agree_with_plain_calls() {
    // Given ratios and 32/64-bit integers, when converted, then the plain result is preserved.
    assert_eq!(best_rational_ratio((11, 4), 100), best_rational(2.75, 100));
    assert_eq!(
        rational_within_ratio((11, 4), (1, 8)),
        rational_within(2.75, 0.125)
    );
    for (small, wide) in [(0_i32, 0_i64), (-3, -3), (7, 7)] {
        assert_eq!(
            best_rational_ratio(small, 100),
            best_rational(f64::from(small), 100)
        );
        assert_eq!(
            best_rational_ratio(wide, 100),
            best_rational(f64::from(small), 100)
        );
    }
    let expected = pade_eval(&[1.0, 0.5], &[1.0, -0.5], 0.5).map(f64::to_bits);
    let actual = pade_eval_ratio(&[(1, 1), (1, 2)], &[(1, 1), (-1, 2)], (1, 2), &mut [0.0; 4])
        .map(f64::to_bits);
    assert_eq!(actual, expected);
    let third = Fraction::new(1, 3).expect("valid fraction");
    assert_eq!(
        best_rational_ratio(third, 100),
        best_rational(1.0 / 3.0, 100)
    );
}

#[test]
fn ratio_forms_reject_invalid_numbers_and_short_scratch() {
    // Given invalid exact numbers or scratch, when called, then conversion fails before outputs change.
    assert!(best_rational_ratio((1, 0), 100).is_err());
    assert!(rational_within_ratio((1, 2), (1, 0)).is_err());
    assert!(best_rational_ratio(9_007_199_254_740_993_i64, 100).is_err());
    assert!(pade_eval_ratio(&[1_i32], &[1_i64], (1, 2), &mut [0.0; 1]).is_err());
    let mut output = [17; 2];
    assert!(pslq_ratio(&[(1, 1), (1, 0)], 100, 1000, &mut output, &mut [0.0; 2]).is_err());
    assert_eq!(output, [17; 2]);
    assert!(find_poly_ratio((1, 0), 100, 1000, &mut output).is_err());
    assert_eq!(output, [17; 2]);
}

#[test]
fn double_double_single_form_rounds_both_components() {
    // Given every defined constant, when converted to f32, then both component bits match rounding.
    for constant in Constant::ALL {
        let (hi, lo) = constant_dd(constant);
        let single = constant_dd_f32(constant);
        assert_eq!(single.0.to_bits(), <f32 as Float>::from_f64(hi).to_bits());
        assert_eq!(single.1.to_bits(), <f32 as Float>::from_f64(lo).to_bits());
    }
}
