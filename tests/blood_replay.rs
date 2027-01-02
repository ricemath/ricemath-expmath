//! Given/When/Then checks of the offline Rust table source and native replay contract.
use std::{fs, path::PathBuf};

fn text(path: &str) -> Option<String> {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)).ok()
}

#[test]
fn rust_case_coverage_and_representation() {
    // Given the deferred batch module, when the example is read, then it covers Error variants only.
    let Some(source) = text("examples/blood_table.rs") else {
        panic!("Rust reference example is required");
    };
    assert!(source.contains("Error::InvalidInput"));
    assert!(source.contains("Error::NoValue"));
    assert!(!source.contains("read_to_string"));
    assert!(!source.contains("include_str!"));
    assert!(!source.contains("std::fs"));
    assert!(source.contains("{error}"));
    assert!(source.contains("\\t"));
}

#[test]
fn successful_native_replay_and_damaged_tables_are_checked_in_gate() {
    // Given the gate step, when inspected, then clean and six damaged-table routes are mandatory.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("blood")
        .exists()
    {
        eprintln!("blood_replay skipped: blood/ is not in this package");
        return;
    }
    let Some(step) = text("tools/gate.d/50-blood.sh") else {
        panic!("Blood replay gate step is required");
    };
    for required in [
        "blood check",
        "blood test",
        "blood lint",
        "blood build check.main",
        "--example blood_table",
        "ulimit -v 8388608",
        "BLOOD_TOOLCHAIN_AUTO=0",
        "BLOOD_OFFLINE=1",
        "removed",
        "duplicated",
        "bit",
        "unknown",
        "missing",
        "reason",
        "ERROR: the Blood functions and the table",
    ] {
        assert!(step.contains(required), "missing {required}");
    }
}

#[test]
fn replay_guardrails_and_deferred_dependencies() {
    // Given missing Padé math, when the workspace is read, then batch has no private stand-ins.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("blood").exists() {
        eprintln!("blood_replay skipped: blood/ is not in this package");
        return;
    }
    assert!(!root.join("blood/expmath/batch.blood").exists());
    let source = text("blood/expmath/error.blood").unwrap();
    assert!(source.contains("pub enum Error"));
    assert!(!source.contains("extern"));
    let replay = text("blood/check/check.blood").unwrap();
    assert!(replay.contains("ERROR: the Blood functions and the table"));
    assert!(!replay.contains("libc"));
}

#[test]
fn port_notices_and_distributed_copies_are_preserved() {
    // Given native ports, when attribution is read, then notices and distributed copies agree.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("blood").exists() {
        eprintln!("blood_replay skipped: blood/ is not in this package");
        return;
    }
    let notice = text("NOTICE").expect("root NOTICE");
    for path in ["go/NOTICE", "fortran/NOTICE"] {
        assert_eq!(text(path).expect("distributed NOTICE"), notice, "{path}");
    }
    for name in ["log", "log1p", "logf", "log1pf"] {
        let source = text(&format!("blood/expmath/math_{name}.blood")).expect("native port");
        assert!(source.starts_with("// origin: FreeBSD"), "{name}");
        assert!(
            source.contains("Copyright (C) 1993 by Sun Microsystems"),
            "{name}"
        );
        assert!(source.contains("is preserved."), "{name}");
        assert!(source.contains(&format!("priv fn {name}(")), "{name}");
    }
    for name in ["asinh", "asinhf"] {
        let source = text(&format!("blood/expmath/math_{name}.blood")).expect("native port");
        assert!(source.starts_with("// libm 0.2.16 (MIT)"));
        assert!(source.contains(&format!("priv fn {name}(")));
    }
}

#[test]
fn pade_port_has_both_precisions_and_table_rows() {
    // Given the Padé port, when its sources are read, then each public function has a Blood
    // form for both precisions, a unit test and a replay branch, and the example embeds its inputs.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("blood")
        .exists()
    {
        return;
    }
    let port = text("blood/expmath/pade.blood").expect("pade port");
    let tests = text("blood/expmath/pade_tests.blood").expect("pade tests");
    let replay = text("blood/check/pade_replay.blood").expect("pade replay");
    for name in [
        "pade",
        "pade_eval",
        "series_reciprocal",
        "series_exp",
        "series_log",
    ] {
        assert!(port.contains(&format!("pub fn {name}(")), "{name}");
        assert!(port.contains(&format!("pub fn {name}_f32(")), "{name}_f32");
        assert!(replay.contains(&format!("\"{name}\"")), "{name} replay");
        assert!(
            replay.contains(&format!("\"{name}_f32\"")),
            "{name}_f32 replay"
        );
    }
    assert!(tests.matches("test \"").count() >= 10);
    let example = text("examples/blood_kernel_cases/pade.rs").expect("pade rows");
    assert!(!example.contains("read_to_string") && !example.contains("include_str!"));
}

#[test]
fn contfrac_port_has_both_precisions_wide_integer_and_table_rows() {
    // Given the continued-fraction port, when its sources are read, then each public function has
    // its Blood forms, a replay branch, wide-integer tests, and the example embeds its inputs.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("blood")
        .exists()
    {
        return;
    }
    let port = text("blood/expmath/contfrac.blood").expect("contfrac port");
    let wide = text("blood/expmath/wide.blood").expect("wide port");
    let wide_tests = text("blood/expmath/wide_tests.blood").expect("wide tests");
    let tests = text("blood/expmath/contfrac_tests.blood").expect("contfrac tests");
    let replay = text("blood/check/contfrac_replay.blood").expect("contfrac replay");
    for name in ["cf_terms", "cf_value"] {
        assert!(port.contains(&format!("pub fn {name}(")), "{name}");
        assert!(port.contains(&format!("pub fn {name}_f32(")), "{name}_f32");
        assert!(replay.contains(&format!("\"{name}\"")), "{name} replay");
        assert!(
            replay.contains(&format!("\"{name}_f32\"")),
            "{name}_f32 replay"
        );
    }
    assert!(port.contains("pub fn convergents("));
    assert!(replay.contains("\"convergents\""));
    assert!(port.contains("// Not ported: cf_terms_ratio"));
    for name in ["w_add", "w_sub", "w_mul64", "w_divmod"] {
        assert!(wide.contains(&format!("fn {name}(")), "{name}");
        assert!(wide_tests.contains(name), "{name} test");
    }
    assert!(tests.matches("test \"").count() >= 10);
    let example = text("examples/blood_kernel_cases/contfrac.rs").expect("contfrac rows");
    assert!(!example.contains("read_to_string") && !example.contains("include_str!"));
}

#[test]
fn pslq_constants_port_has_both_precisions_tests_replay_and_native_sources() {
    // Given the PSLQ and constants ports, when their sources are read, then each public function
    // has its Blood forms, adjacent tests and a replay branch, and no source links a native library.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("blood")
        .exists()
    {
        return;
    }
    let pslq = text("blood/expmath/pslq.blood").expect("pslq port");
    let constants = text("blood/expmath/constants.blood").expect("constants port");
    let pslq_tests = text("blood/expmath/pslq_tests.blood").expect("pslq tests");
    let constants_tests = text("blood/expmath/constants_tests.blood").expect("constants tests");
    let replay = text("blood/check/pslq_replay.blood").expect("pslq replay");
    let gate = text("tools/gate.d/50-blood.sh").expect("blood gate");
    for name in ["pslq", "pslq_f32"] {
        assert!(pslq.contains(&format!("pub fn {name}(")), "{name}");
        assert!(replay.contains(&format!("\"{name}\"")), "{name} replay");
    }
    assert!(pslq.contains("// Not ported: pslq_ratio"));
    for name in ["constant", "constant_f32", "constant_dd", "constant_dd_f32"] {
        assert!(constants.contains(&format!("pub fn {name}(")), "{name}");
        assert!(replay.contains(&format!("\"{name}\"")), "{name} replay");
    }
    assert!(pslq_tests.matches("test \"").count() >= 10);
    assert!(constants_tests.matches("test \"").count() >= 5);
    for source in [&pslq, &constants, &pslq_tests, &constants_tests, &replay] {
        assert!(!source.contains("extern"), "no extern in the ports");
    }
    for mutation in ["no_pslq", "no_pslq_f32", "no_constants", "no_constant_dd"] {
        assert!(gate.contains(&format!("'{mutation}'")), "{mutation}");
    }
    for file in ["pslq.rs", "constants.rs"] {
        let rows = text(&format!("examples/blood_kernel_cases/{file}")).expect("rows");
        assert!(!rows.contains("read_to_string") && !rows.contains("include_str!"));
    }
}

#[test]
fn identify_port_has_both_precisions_tests_and_replay() {
    // Given the identify port, when its sources are read, then each public function has its Blood
    // forms, adjacent tests and a replay branch, and no source links a native library.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("blood")
        .exists()
    {
        return;
    }
    let port = text("blood/expmath/identify.blood").expect("identify port");
    let tests = text("blood/expmath/identify_tests.blood").expect("identify tests");
    let replay = text("blood/check/identify_replay.blood").expect("identify replay");
    for name in [
        "find_poly",
        "find_poly_f32",
        "identify_linear",
        "identify_linear_f32",
    ] {
        assert!(port.contains(&format!("pub fn {name}(")), "{name}");
        assert!(replay.contains(&format!("\"{name}\"")), "{name} replay");
    }
    assert!(port.contains("// Not ported: find_poly_ratio"));
    assert!(tests.matches("test \"").count() >= 8);
    for source in [&port, &tests, &replay] {
        assert!(!source.contains("extern"), "no extern in the port");
    }
    let rows = text("examples/blood_kernel_cases/identify.rs").expect("rows");
    assert!(!rows.contains("read_to_string") && !rows.contains("include_str!"));
}

#[test]
fn quadratic_port_has_each_function_tests_replay_and_native_sources() {
    // Given the quadratic port, when its sources are read, then each public function has a Blood
    // form, a replay branch and adjacent tests, and no source links a native library.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("blood")
        .exists()
    {
        return;
    }
    let port = text("blood/expmath/quadratic.blood").expect("quadratic port");
    let tests = text("blood/expmath/quadratic_tests.blood").expect("quadratic tests");
    let replay = text("blood/check/quadratic_replay.blood").expect("quadratic replay");
    for name in [
        "sqrt_cf",
        "pell",
        "quadratic_cf",
        "pell_negative",
        "pell_nth",
        "pell_general",
        "pell_general_next",
    ] {
        assert!(port.contains(&format!("pub fn {name}(")), "{name}");
        assert!(replay.contains(&format!("\"{name}\"")), "{name} replay");
    }
    assert!(tests.matches("test \"").count() >= 10);
    for source in [&port, &tests, &replay] {
        assert!(!source.contains("extern"), "no extern in the port");
    }
    let example = text("examples/blood_kernel_cases/quadratic.rs").expect("quadratic rows");
    assert!(!example.contains("read_to_string") && !example.contains("include_str!"));
}

#[test]
fn rational_port_has_each_function_tests_replay_and_native_sources() {
    // Given the rational port, when its sources are read, then each public function has a Blood
    // form, a replay branch and adjacent tests, and no source links a native library.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("blood")
        .exists()
    {
        return;
    }
    let port = text("blood/expmath/rational.blood").expect("rational port");
    let tests = text("blood/expmath/rational_tests.blood").expect("rational tests");
    let replay = text("blood/check/rational_replay.blood").expect("rational replay");
    for name in [
        "farey_neighbors",
        "simplest_between",
        "best_rational",
        "best_rational_f32",
        "rational_within",
        "rational_within_f32",
    ] {
        assert!(port.contains(&format!("pub fn {name}(")), "{name}");
        assert!(replay.contains(&format!("\"{name}\"")), "{name} replay");
    }
    for name in ["best_rational_ratio", "rational_within_ratio"] {
        assert!(port.contains(&format!("// Not ported: {name}:")), "{name}");
    }
    assert!(tests.matches("test \"").count() >= 10);
    for source in [&port, &tests, &replay] {
        assert!(!source.contains("extern"), "no extern in the port");
    }
}

#[test]
fn lll_initial_port_has_each_function_tests_replay_and_native_sources() {
    // Given the initial lll port, when its sources are read, then each of the first two public
    // functions has a Blood form, a replay branch and adjacent tests, and no source links a
    // native library.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("blood")
        .exists()
    {
        return;
    }
    let port = text("blood/expmath/lll.blood").expect("lll port");
    let tests = text("blood/expmath/lll_tests.blood").expect("lll tests");
    let replay = text("blood/check/lll_replay.blood").expect("lll replay");
    for name in ["lll_reduce", "hermite_normal_form"] {
        assert!(port.contains(&format!("pub fn {name}(")), "{name}");
        assert!(replay.contains(&format!("\"{name}\"")), "{name} replay");
    }
    assert!(tests.matches("test \"").count() >= 6);
    for source in [&port, &tests, &replay] {
        assert!(!source.contains("extern"), "no extern in the port");
    }
    let example = text("examples/blood_kernel_cases/lll.rs").expect("lll rows");
    assert!(!example.contains("read_to_string") && !example.contains("include_str!"));
}
