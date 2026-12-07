//! Bit-exact C/core fixture replay and concurrent caller isolation.
#[cfg(test)]
mod tests {
    use core::{ffi::c_char, ptr};
    use ricemath_expmath::{Constant, Error, Float};
    use ricemath_expmath_capi::{self as c, RmExpmathErrorDetail as Detail};
    const FILES: [(&str, &str); 2] = [
        ("cases.tsv", include_str!("../../tests/fixtures/cases.tsv")),
        (
            "cases_f32.tsv",
            include_str!("../../tests/fixtures/cases_f32.tsv"),
        ),
    ];
    const COUNTS: [(&str, usize, usize); 15] = [
        ("constant", 12, 0),
        ("constant_dd", 12, 0),
        ("cf_terms", 23, 6),
        ("convergents", 15, 7),
        ("cf_value", 11, 3),
        ("best_rational", 21, 5),
        ("rational_within", 19, 7),
        ("sqrt_cf", 18, 0),
        ("pell", 19, 7),
        ("pade", 16, 4),
        ("pade_eval", 12, 4),
        ("lll_reduce", 18, 8),
        ("pslq", 18, 8),
        ("find_poly", 13, 6),
        ("identify_linear", 11, 6),
    ];
    #[derive(Debug)]
    struct Case<'a> {
        function: &'a str,
        label: &'a str,
        args: Vec<&'a str>,
        error: &'a str,
        rows: usize,
    }
    impl Case<'_> {
        fn number<T: core::str::FromStr + Default>(&self, i: usize) -> T {
            self.args
                .get(i)
                .and_then(|s| s.parse().ok())
                .unwrap_or_default()
        }
        fn iterations(&self) -> u32 {
            u32::try_from(self.number::<u64>(1)).unwrap_or(0)
        }
        fn arg<T: Float>(&self, i: usize) -> T {
            T::from_f64(
                self.args
                    .get(i)
                    .map_or(f64::NAN, |s| s.parse::<f64>().unwrap()),
            )
        }
        fn floats<T: Float>(&self, start: usize, end: usize) -> Vec<T> {
            (start..end).map(|i| self.arg(i)).collect()
        }
        fn ints(&self, start: usize) -> Vec<i64> {
            (start..self.args.len())
                .map(|i| self.number::<i64>(i))
                .collect()
        }
    }
    fn cases(text: &str) -> Vec<Case<'_>> {
        let mut lines = text.lines().filter(|s| !s.starts_with('#'));
        assert_eq!(
            lines.next(),
            Some("function\tcase\targs\tindex\terror\to\tscale\tk\tx")
        );
        let mut result: Vec<Case<'_>> = Vec::new();
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            let [function, label, args, _, error, _, _, _, _] = fields.as_slice() else {
                panic!("bad row")
            };
            if !COUNTS.iter().any(|(f, _, _)| f == function) {
                continue;
            }
            if matches!(*function, "constant" | "constant_dd")
                && args.parse::<usize>().unwrap() > 11
            {
                continue;
            }
            if let Some(last) = result.last_mut() {
                if last.function == *function && last.label == *label {
                    last.rows += 1;
                    continue;
                }
            }
            result.push(Case {
                function,
                label,
                args: if *args == "-" {
                    vec![]
                } else {
                    args.split(',').collect()
                },
                error,
                rows: 1,
            });
        }
        result
    }
    // Independent parameter names and explicit positions of permitted core errors.
    macro_rules! error_table {
        ($( $function:literal => $params:expr; $( $field:literal : $position:literal ),*; )*) => {
            fn parameters(function: &str) -> &'static [&'static str] {
                match function { $( $function => $params, )* _ => panic!("uncovered function") }
            }
            fn position(function: &str, field: &str) -> i32 {
                match (function, field) { $( $( ($function, $field) => $position, )* )*
                    _ => panic!("missing error position: {function} {field}"), }
            }
        };
    }
    error_table! {
        "constant" => &["c", "out"];;
        "constant_dd" => &["c", "out_hi", "out_lo"];;
        "cf_terms" => &["x", "terms", "terms_len", "out_n", "out_complete"]; "x": 0, "terms": 1;
        "convergents" => &["terms", "terms_len", "p", "p_len", "q", "q_len"]; "terms": 0, "p": 2, "q": 4;
        "cf_value" => &["terms", "terms_len", "out"]; "terms": 0;
        "best_rational" => &["x", "max_den", "out_p", "out_q"]; "x": 0, "max_den": 1;
        "rational_within" => &["x", "tol", "out_p", "out_q"]; "x": 0, "tol": 1;
        "sqrt_cf" => &["n", "terms", "terms_len", "out_a0", "out_period"];;
        "pell" => &["n", "out_x", "out_y"]; "n": 0;
        "pade" => &["c", "c_len", "num", "num_len", "den", "den_len", "work", "work_len"]; "c": 0, "num": 2, "den": 4, "work": 6;
        "pade_eval" => &["num", "num_len", "den", "den_len", "x", "out"]; "num": 0, "den": 2, "x": 4;
        "pslq" => &["x", "x_len", "max_coeff", "max_iter", "rel", "rel_len", "out"]; "x": 0, "max_coeff": 2, "rel": 4;
        "lll_reduce" => &["basis", "basis_len", "dim", "out"]; "basis": 0, "dim": 2;
        "find_poly" => &["x", "max_coeff", "max_iter", "coeffs", "coeffs_len"]; "x": 0, "max_coeff": 1, "coeffs": 3;
        "identify_linear" => &["x", "basis", "basis_len", "max_coeff", "max_iter", "coeffs", "coeffs_len"]; "x": 0, "basis": 1, "max_coeff": 3, "coeffs": 5;
    }
    fn expected_code(function: &str, error: &Error) -> (i32, String) {
        let kind = match error {
            Error::InvalidInput { .. } => 1,
            Error::NoValue { .. } => 2,
            _ => 5,
        };
        match error {
            Error::InvalidInput { name, .. } => {
                let position = position(function, name);
                (kind + 256 * (position + 1), format!("InvalidInput:{name}"))
            }
            Error::NoValue { .. } => (kind, "NoValue".into()),
            _ => panic!("unknown error"),
        }
    }
    fn detail(fill: u8) -> Detail {
        let value = u64::from(fill);
        Detail {
            code: i32::from(fill),
            set: u32::from(fill),
            expected: value,
            found: value,
            index: value,
            expected_value: f64::from(fill),
            found_value: f64::from(fill),
            field: [c_char::from_ne_bytes([fill]); 32],
            reason: [c_char::from_ne_bytes([fill]); 128],
        }
    }
    macro_rules! state {
        ($( $field:ident: $ty:ty = $initial:expr; )*) => {
            #[derive(Clone, Debug)]
            struct State<T> { $( $field: $ty, )* }
            impl<T: Float> State<T> {
                fn new() -> Self { Self { $( $field: $initial, )* } }
            }
        };
    }
    state! {
        a: Vec<T> = vec![];
        b: Vec<T> = vec![];
        w: Vec<T> = vec![];
        input: Vec<T> = vec![];
        p: Vec<i64> = vec![];
        q: Vec<i64> = vec![];
        terms: Vec<i64> = vec![];
        unsigned: Vec<u64> = vec![];
        out: T = T::from(91);
        dd: [f64; 2] = [91.0; 2];
        n: usize = 91;
        complete: i32 = 91;
        p_out: i64 = 91;
        uv: [u64; 2] = [91; 2];
        count: u32 = 91;
    }
    impl<T: Float> State<T> {
        fn bits(&self) -> Vec<i128> {
            let mut bits = vec![
                i128::from(self.out.to_f64().to_bits()),
                i128::try_from(self.n).unwrap(),
                i128::from(self.complete),
                i128::from(self.p_out),
                i128::from(self.count),
            ];
            bits.extend(self.dd.map(|v| i128::from(v.to_bits())));
            bits.extend(self.uv.map(i128::from));
            bits.extend(
                [&self.a, &self.b, &self.w, &self.input]
                    .into_iter()
                    .flatten()
                    .map(|v| i128::from(v.to_f64().to_bits())),
            );
            bits.extend(
                [&self.p, &self.q, &self.terms]
                    .into_iter()
                    .flatten()
                    .copied()
                    .map(i128::from),
            );
            bits.extend(self.unsigned.iter().map(|v| i128::from(*v)));
            bits
        }
    }
    #[derive(Debug, PartialEq)]
    struct Outcome {
        code: i32,
        bits: Vec<i128>,
        detail: Detail,
        detail_values: [u64; 2],
    }
    fn compare<T: Float>(
        case: &Case<'_>,
        prepare: impl Fn(&mut State<T>),
        reference: impl Fn(&mut State<T>) -> Result<(), Error>,
        call: impl Fn(&mut State<T>, *mut Detail) -> i32,
    ) -> Result<Outcome, String> {
        let mut start = State::new();
        prepare(&mut start);
        let mut expected = start.clone();
        let result = reference(&mut expected);
        let (code, error, expected_detail) = match result {
            Ok(()) => (0, "-".into(), detail(0)),
            Err(e) => {
                let (code, error) = expected_code(case.function, &e);
                let d = c::fault_of(&e, parameters(case.function)).detail();
                (code, error, d)
            }
        };
        let mut actual = start.clone();
        let mut d = detail(0x5a);
        let outcome = Outcome {
            code: call(&mut actual, &raw mut d),
            bits: actual.bits(),
            detail: d,
            detail_values: [d.expected_value.to_bits(), d.found_value.to_bits()],
        };
        let wanted = Outcome {
            code,
            bits: expected.bits(),
            detail: expected_detail,
            detail_values: [
                expected_detail.expected_value.to_bits(),
                expected_detail.found_value.to_bits(),
            ],
        };
        let null_ok = code == 0 || {
            let mut fresh = start;
            call(&mut fresh, ptr::null_mut()) == code && fresh.bits() == expected.bits()
        };
        if error != case.error || expected_detail.code != code || outcome != wanted || !null_ok {
            return Err(format!(
                "{} {} {:?}: got {outcome:?}, expected {wanted:?}; error {error}, null {null_ok}",
                case.function, case.label, case.args
            ));
        }
        Ok(outcome)
    }
    macro_rules! select {
        (wide, $wide:path, $narrow:path) => {
            $wide
        };
        (narrow, $wide:path, $narrow:path) => {
            $narrow
        };
    }
    macro_rules! row {
        ($t:ty, $which:ident, $case:ident, $alias:ident, $core:path, $wide:path, $narrow:path, $s:ident, $setup:block, $expr:expr, ($($arg:expr),*), $v:pat, $write:block) => {{
            use $core as $alias;
            compare::<$t>($case, |$s| { let _ = &$s; $setup }, |$s| { let $v = $expr; $write; Ok(()) }, |$s, d| {
                // SAFETY: live, aligned, disjoint owned buffers and scalars; empty vectors are non-null.
                unsafe { select!($which, $wide, $narrow)($($arg),*, d) }
            })
        }};
    }
    macro_rules! define_runner {
        ($name:ident, $t:ty, $which:ident; $case:ident, $alias:ident; $( $function:literal => $core:path, $wide:path, $narrow:path; $s:ident; $setup:block; $expr:expr; $args:tt; $v:pat => $write:block; )*) => {
            fn $name($case: &Case<'_>) -> Result<Outcome, String> {
                match $case.function {
                    $( $function => row!($t, $which, $case, $alias, $core, $wide, $narrow, $s, $setup, $expr, $args, $v, $write), )*
                    _ => panic!("uncovered function"),
                }
            }
        };
    }
    macro_rules! call_table {
        ($name:ident, $t:ty, $which:ident) => {
            define_runner! { $name, $t, $which; case, core_fn;
                "constant" => ricemath_expmath::constants::constant, c::rm_expmath_constant, c::rm_expmath_constant_f32; s; {}; core_fn(Constant::ALL[case.number::<usize>(0)]); (i32::try_from(case.number::<usize>(0)).unwrap(), &raw mut s.out); v => { s.out = v; };
                "constant_dd" => ricemath_expmath::constants::constant_dd, c::rm_expmath_constant_dd, c::rm_expmath_constant_dd; s; {}; core_fn(Constant::ALL[case.number::<usize>(0)]); ( i32::try_from(case.number::<usize>(0)).unwrap(), &raw mut s.dd[0], &raw mut s.dd[1] ); (hi, lo) => { s.dd[0] = hi; s.dd[1] = lo; };
                "cf_terms" => ricemath_expmath::contfrac::cf_terms, c::rm_expmath_cf_terms, c::rm_expmath_cf_terms_f32; s; { s.p = vec![91; case.number::<usize>(1)]; }; core_fn(case.arg::<$t>(0), &mut s.p)?; ( case.arg::<$t>(0), s.p.as_mut_ptr(), s.p.len(), &raw mut s.n, &raw mut s.complete ); (n, b) => { s.n = n; s.complete = i32::from(b); };
                "convergents" => ricemath_expmath::contfrac::convergents, c::rm_expmath_convergents, c::rm_expmath_convergents; s; { s.terms = case.ints(2); s.p = vec![91; case.number::<usize>(0)]; s.q = vec![91; case.number::<usize>(1)]; }; core_fn(&s.terms, &mut s.p, &mut s.q)?; ( s.terms.as_ptr(), s.terms.len(), s.p.as_mut_ptr(), s.p.len(), s.q.as_mut_ptr(), s.q.len() ); () => {};
                "cf_value" => ricemath_expmath::contfrac::cf_value, c::rm_expmath_cf_value, c::rm_expmath_cf_value_f32; s; { s.terms = case.ints(0); }; core_fn(&s.terms)?; (s.terms.as_ptr(), s.terms.len(), &raw mut s.out); v => { s.out = v; };
                "best_rational" => ricemath_expmath::rational::best_rational, c::rm_expmath_best_rational, c::rm_expmath_best_rational_f32; s; {}; core_fn(case.arg::<$t>(0), u32::try_from(case.number::<u64>(1)).unwrap_or(0))?; ( case.arg::<$t>(0), u32::try_from(case.number::<u64>(1)).unwrap_or(0), &raw mut s.p_out, &raw mut s.count ); (p, q) => { s.p_out = p; s.count = q; };
                "rational_within" => ricemath_expmath::rational::rational_within, c::rm_expmath_rational_within, c::rm_expmath_rational_within_f32; s; {}; core_fn(case.arg::<$t>(0), case.arg::<$t>(1))?; ( case.arg::<$t>(0), case.arg::<$t>(1), &raw mut s.p_out, &raw mut s.count ); (p, q) => { s.p_out = p; s.count = q; };
                "sqrt_cf" => ricemath_expmath::quadratic::sqrt_cf, c::rm_expmath_sqrt_cf, c::rm_expmath_sqrt_cf; s; { s.unsigned = vec![91; case.number::<usize>(1)]; }; core_fn(case.number::<u64>(0), &mut s.unsigned); ( case.number::<u64>(0), s.unsigned.as_mut_ptr(), s.unsigned.len(), &raw mut s.uv[0], &raw mut s.n ); (a, n) => { s.uv[0] = a; s.n = n; };
                "pell" => ricemath_expmath::quadratic::pell, c::rm_expmath_pell, c::rm_expmath_pell; s; {}; core_fn(case.number::<u64>(0))?; (case.number::<u64>(0), &raw mut s.uv[0], &raw mut s.uv[1]); (u, v) => { s.uv[0] = u; s.uv[1] = v; };
                "pade" => ricemath_expmath::pade::pade, c::rm_expmath_pade, c::rm_expmath_pade_f32; s; { s.input = case.floats(3, case.args.len()); s.a = vec![<$t>::from(91_u16); case.number::<usize>(0) + 1]; s.b = vec![<$t>::from(91_u16); case.number::<usize>(1) + 1]; s.w = vec![<$t>::from(91_u16); case.number::<usize>(2)]; }; core_fn(&s.input, &mut s.a, &mut s.b, &mut s.w)?; ( s.input.as_ptr(), s.input.len(), s.a.as_mut_ptr(), s.a.len(), s.b.as_mut_ptr(), s.b.len(), s.w.as_mut_ptr(), s.w.len() ); () => {};
                "pade_eval" => ricemath_expmath::pade::pade_eval, c::rm_expmath_pade_eval, c::rm_expmath_pade_eval_f32; s; { s.a = case.floats(2, 3 + case.number::<usize>(0)); s.b = case.floats(3 + case.number::<usize>(0), 4 + case.number::<usize>(0) + case.number::<usize>(1)); }; core_fn(&s.a, &s.b, case.arg::<$t>(4 + case.number::<usize>(0) + case.number::<usize>(1)))?; ( s.a.as_ptr(), s.a.len(), s.b.as_ptr(), s.b.len(), case.arg::<$t>(4 + case.number::<usize>(0) + case.number::<usize>(1)), &raw mut s.out ); v => { s.out = v; };
                "pslq" => ricemath_expmath::pslq::pslq, c::rm_expmath_pslq, c::rm_expmath_pslq_f32; s; { s.input = case.floats(2, case.args.len()); s.p = vec![91; s.input.len() - usize::from(case.label == "short_rel")]; }; core_fn(&s.input, case.number::<i64>(0), case.iterations(), &mut s.p)?; ( s.input.as_ptr(), s.input.len(), case.number::<i64>(0), case.iterations(), s.p.as_mut_ptr(), s.p.len(), &raw mut s.count ); v => { s.count = v; };
                "lll_reduce" => ricemath_expmath::lll::lll_reduce, c::rm_expmath_lll_reduce, c::rm_expmath_lll_reduce; s; { s.p = case.ints(1); }; core_fn(&mut s.p, case.number::<usize>(0))?; (s.p.as_mut_ptr(), s.p.len(), case.number::<usize>(0), &raw mut s.count); v => { s.count = v; };
                "find_poly" => ricemath_expmath::identify::find_poly, c::rm_expmath_find_poly, c::rm_expmath_find_poly_f32; s; { s.p = vec![91; case.number::<usize>(2) + 1]; }; core_fn(case.arg::<$t>(3), case.number::<i64>(0), case.iterations(), &mut s.p)?; ( case.arg::<$t>(3), case.number::<i64>(0), case.iterations(), s.p.as_mut_ptr(), s.p.len() ); () => {};
                "identify_linear" => ricemath_expmath::identify::identify_linear, c::rm_expmath_identify_linear, c::rm_expmath_identify_linear_f32; s; { s.input = case.floats(4, case.args.len()); s.p = vec![91; case.number::<usize>(2)]; }; core_fn( case.arg::<$t>(3), &s.input, case.number::<i64>(0), case.iterations(), &mut s.p )?; ( case.arg::<$t>(3), s.input.as_ptr(), s.input.len(), case.number::<i64>(0), case.iterations(), s.p.as_mut_ptr(), s.p.len() ); () => {};
            }
        };
    }
    call_table!(run64, f64, wide);
    call_table!(run32, f32, narrow);
    #[test]
    fn replay() {
        let mut failures = Vec::new();
        for (file_index, (file, text)) in FILES.into_iter().enumerate() {
            let cases = cases(text);
            for (function, mut count, errors) in COUNTS {
                if file_index == 1 {
                    count -= match function {
                        "pslq" => 3,
                        "find_poly" => 2,
                        "identify_linear" => 1,
                        _ => 0,
                    };
                }
                let matching: Vec<_> = cases.iter().filter(|c| c.function == function).collect();
                assert_eq!(
                    (
                        matching.len(),
                        matching.iter().filter(|c| c.error != "-").count()
                    ),
                    (count, errors),
                    "{file} {function}"
                );
            }
            let totals = (
                cases.len(),
                cases.iter().map(|c| c.rows).sum::<usize>(),
                cases.iter().filter(|c| c.error != "-").count(),
            );
            assert_eq!(
                totals,
                if file_index == 0 {
                    (238, 1235, 71)
                } else {
                    (232, 1103, 71)
                }
            );
            println!(
                "{file}: {} cases ({} rows, {} error cases)",
                totals.0, totals.1, totals.2
            );
            for case in &cases {
                if let Err(e) = if file_index == 0 {
                    run64(case)
                } else {
                    run32(case)
                } {
                    failures.push(format!("{file}: {e}"));
                }
            }
        }
        let total = failures.len();
        failures.truncate(20);
        assert!(total == 0, "{total} differences:\n{}", failures.join("\n"));
    }
    /// Check one C call against the core error: code layout, detail record and null-detail form.
    fn verify_ext(
        function: &str,
        params: &[&str],
        core: Option<&Error>,
        code: i32,
        d: &Detail,
        again: i32,
    ) {
        match core {
            None => {
                assert_eq!((code, again), (0, 0), "{function}");
            }
            Some(e) => {
                let want = match e {
                    Error::InvalidInput { name, .. } => {
                        let at = params.iter().position(|p| p == name).expect("named parameter");
                        1 + 256 * (i32::try_from(at).unwrap() + 1)
                    }
                    Error::NoValue { .. } => 2,
                    _ => panic!("unexpected core error {e:?}"),
                };
                assert_eq!((code, again), (want, want), "{function} {e:?}");
                assert_eq!(*d, c::fault_of(e, params).detail(), "{function} {e:?}");
                assert_eq!(d.code, want, "{function}");
            }
        }
    }
    /// Extension functions, both aliases: values and error details match the core, success after error is clean.
    #[test]
    fn extensions_integer_functions() {
        let mut errors = 0;
        let mut successes = 0;
        for n in [0_u64, 1, 2, 3, 4, 13, 61, 122, 1000, u64::MAX] {
            for wide in [true, false] {
                let (mut x, mut y) = (91_u64, 91_u64);
                let core = ricemath_expmath::quadratic::pell_negative(n);
                let mut d = detail(0x5a);
                // SAFETY: live, aligned, distinct scalars.
                let code = unsafe {
                    if wide {
                        c::rm_expmath_pell_negative(n, &raw mut x, &raw mut y, &raw mut d)
                    } else {
                        c::rm_expmath_pell_negative_f32(n, &raw mut x, &raw mut y, &raw mut d)
                    }
                };
                let (mut x2, mut y2) = (91_u64, 91_u64);
                // SAFETY: as above; null detail is permitted.
                let again = unsafe {
                    c::rm_expmath_pell_negative(n, &raw mut x2, &raw mut y2, ptr::null_mut())
                };
                verify_ext("pell_negative", &["n", "out_x", "out_y"], core.as_ref().err(), code, &d, again);
                match core {
                    Ok(v) => {
                        assert_eq!((x, y), v);
                        successes += 1;
                    }
                    Err(_) => {
                        assert_eq!((x, y), (91, 91), "no write on error");
                        errors += 1;
                    }
                }
            }
            for k in [0_u32, 1, 2, 5, 40] {
                let core = ricemath_expmath::quadratic::pell_nth(n, k);
                let (mut x, mut y) = (91_u64, 91_u64);
                let mut d = detail(0x5a);
                // SAFETY: live, aligned, distinct scalars.
                let code = unsafe { c::rm_expmath_pell_nth_f32(n, k, &raw mut x, &raw mut y, &raw mut d) };
                let (mut x2, mut y2) = (91_u64, 91_u64);
                // SAFETY: as above.
                let again = unsafe { c::rm_expmath_pell_nth(n, k, &raw mut x2, &raw mut y2, ptr::null_mut()) };
                verify_ext("pell_nth", &["n", "k", "out_x", "out_y"], core.as_ref().err(), code, &d, again);
                match core {
                    Ok(v) => {
                        assert_eq!(((x, y), (x2, y2)), (v, v));
                        successes += 1;
                    }
                    Err(_) => {
                        assert_eq!((x, y), (91, 91));
                        errors += 1;
                    }
                }
            }
        }
        for (n, x0, y0) in [(122_u64, 11_u64, 1_u64), (122, 0, 0), (0, 1, 1), (122, 5, 3), (13, 18, 5), (2, u64::MAX, 1)] {
            let core = ricemath_expmath::quadratic::pell_general_next(n, x0, y0);
            let (mut x, mut y) = (91_u64, 91_u64);
            let mut d = detail(0x5a);
            // SAFETY: live, aligned, distinct scalars.
            let code = unsafe { c::rm_expmath_pell_general_next(n, x0, y0, &raw mut x, &raw mut y, &raw mut d) };
            let (mut x2, mut y2) = (91_u64, 91_u64);
            // SAFETY: as above.
            let again = unsafe { c::rm_expmath_pell_general_next_f32(n, x0, y0, &raw mut x2, &raw mut y2, ptr::null_mut()) };
            verify_ext("pell_general_next", &["n", "x", "y", "out_x", "out_y"], core.as_ref().err(), code, &d, again);
            match core {
                Ok(v) => {
                    assert_eq!(((x, y), (x2, y2)), (v, v));
                    successes += 1;
                }
                Err(_) => errors += 1,
            }
        }
        for (p1, q1, p2, q2) in [(11_i64, 31_u32, 12_i64, 31_u32), (0, 1, 1, 1), (1, 0, 1, 2), (3, 2, 1, 2), (-5, 3, -1, 3), (1, 2, 1, 2), (0, 0, 0, 0)] {
            let core = ricemath_expmath::rational::simplest_between(p1, q1, p2, q2);
            let (mut a, mut b) = (91_i64, 91_u32);
            let mut d = detail(0x5a);
            // SAFETY: live, aligned, distinct scalars.
            let code = unsafe { c::rm_expmath_simplest_between(p1, q1, p2, q2, &raw mut a, &raw mut b, &raw mut d) };
            let (mut a2, mut b2) = (91_i64, 91_u32);
            // SAFETY: as above.
            let again = unsafe { c::rm_expmath_simplest_between_f32(p1, q1, p2, q2, &raw mut a2, &raw mut b2, ptr::null_mut()) };
            verify_ext("simplest_between", &["p1", "q1", "p2", "q2", "out_p", "out_q"], core.as_ref().err(), code, &d, again);
            match core {
                Ok(v) => {
                    assert_eq!(((a, b), (a2, b2)), (v, v));
                    successes += 1;
                }
                Err(_) => {
                    assert_eq!((a, b), (91, 91));
                    errors += 1;
                }
            }
        }
        for (p, q, n) in [(11_i64, 17_u32, 31_u32), (-6, 1, 12), (0, 1, 1), (1, 0, 5), (1, 2, 0), (5, 3, 1), (i64::MAX, 1, 3)] {
            let core = ricemath_expmath::rational::farey_neighbors(p, q, n);
            let (mut a, mut b, mut cc, mut dd) = (91_i64, 91_u32, 91_i64, 91_u32);
            let mut d = detail(0x5a);
            // SAFETY: live, aligned, distinct scalars.
            let code = unsafe { c::rm_expmath_farey_neighbors_f32(p, q, n, &raw mut a, &raw mut b, &raw mut cc, &raw mut dd, &raw mut d) };
            let again = unsafe {
                let (mut a2, mut b2, mut c2, mut d2) = (91_i64, 91_u32, 91_i64, 91_u32);
                // SAFETY: as above.
                c::rm_expmath_farey_neighbors(p, q, n, &raw mut a2, &raw mut b2, &raw mut c2, &raw mut d2, ptr::null_mut())
            };
            verify_ext("farey_neighbors", &["p", "q", "n", "left_num", "left_den", "right_num", "right_den"], core.as_ref().err(), code, &d, again);
            match core {
                Ok(((l1, l2), (r1, r2))) => {
                    assert_eq!((a, b, cc, dd), (l1, l2, r1, r2));
                    successes += 1;
                }
                Err(_) => {
                    assert_eq!((a, b, cc, dd), (91, 91, 91, 91));
                    errors += 1;
                }
            }
        }
        assert!(errors >= 8 && successes >= 20, "coverage: {errors} errors, {successes} successes");
    }
    #[test]
    fn threads() {
        let cases: Vec<_> = cases(FILES[0].1)
            .into_iter()
            .filter(|c| matches!(c.function, "best_rational" | "pslq" | "cf_value"))
            .collect();
        let expected: Vec<_> = cases.iter().map(|c| run64(c).unwrap()).collect();
        std::thread::scope(|scope| {
            for start in 0..4 {
                let (cases, expected) = (&cases, &expected);
                scope.spawn(move || {
                    for _ in 0..3 {
                        for offset in 0..cases.len() {
                            let i = (start + offset) % cases.len();
                            assert_eq!(run64(&cases[i]).unwrap(), expected[i], "{:?}", cases[i]);
                        }
                    }
                });
            }
        });
    }
}
