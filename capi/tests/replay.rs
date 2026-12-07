//! C/core replay, independent extension fixtures, and concurrent caller isolation.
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
    fn extension_parameters(name: &str) -> &'static [&'static str] {
        match name {
            "series_reciprocal" | "series_exp" | "series_log" => &["f", "f_len", "out", "out_len"],
            "hermite_normal_form" => &["a", "a_len", "cols", "out"],
            "smith_normal_form" => &["a", "a_len", "cols", "diag", "diag_len", "out"],
            "integer_kernel" => &["a", "a_len", "cols", "kernel", "kernel_len", "out"],
            "solve_integer" => &["a", "a_len", "cols", "b", "b_len", "x", "x_len"],
            "pell_negative" => &["n", "out_x", "out_y"],
            "pell_nth" => &["n", "k", "out_x", "out_y"],
            "pell_general_next" => &["n", "x", "y", "out_x", "out_y"],
            "pell_general" => &["n", "c", "out", "out_len", "out_count"],
            "quadratic_cf" => &["p", "q", "d", "terms", "terms_len", "out_k", "out_period"],
            "simplest_between" => &["p1", "q1", "p2", "q2", "out_p", "out_q"],
            "farey_neighbors" => &[
                "p",
                "q",
                "n",
                "left_num",
                "left_den",
                "right_num",
                "right_den",
            ],
            _ => panic!("unknown extension {name}"),
        }
    }
    #[derive(Debug, PartialEq)]
    enum Value {
        Integer(i128),
        Real(f64),
    }
    fn integer(v: impl TryInto<i128>) -> Value {
        Value::Integer(v.try_into().ok().unwrap())
    }
    macro_rules! extension_call {
        ($which:ident, $detail:expr; $wide:ident, $narrow:ident; $($arg:expr),*) => {{
            // SAFETY: arguments point to live, aligned, disjoint owned storage;
            // the detail is caller-owned or null and lengths match allocations.
            unsafe { select!($which, c::$wide, c::$narrow)($($arg),*, $detail) }
        }};
    }
    macro_rules! extension_runner {
        ($runner:ident, $t:ty, $which:ident) => {
            fn $runner(name: &str, label: &str, raw: &str, detail: *mut Detail) -> (i32, Vec<Value>) {
                let args: Vec<_> = raw.split(',').collect();
                let z = |n: usize| args[n].parse::<usize>().unwrap();
                let mut values = Vec::new();
                let code = match name {
                    "series_reciprocal" | "series_exp" | "series_log" => {
                        let f: Vec<$t> = args[1..].iter().map(|v| <$t>::from_f64(v.parse().unwrap())).collect();
                        let mut out = vec![<$t>::ZERO; z(0)];
                        let code = match name {
                            "series_reciprocal" => extension_call!($which, detail; rm_expmath_series_reciprocal, rm_expmath_series_reciprocal_f32; f.as_ptr(), f.len(), out.as_mut_ptr(), out.len()),
                            "series_exp" => extension_call!($which, detail; rm_expmath_series_exp, rm_expmath_series_exp_f32; f.as_ptr(), f.len(), out.as_mut_ptr(), out.len()),
                            _ => extension_call!($which, detail; rm_expmath_series_log, rm_expmath_series_log_f32; f.as_ptr(), f.len(), out.as_mut_ptr(), out.len()),
                        };
                        values.extend(out.into_iter().map(|v| Value::Real(v.to_f64())));
                        code
                    }
                    "hermite_normal_form" | "smith_normal_form" => {
                        let cols = z(0);
                        let mut a: Vec<i64> = args[1..].iter().map(|v| v.parse().unwrap()).collect();
                        let rows = a.len().checked_div(cols).unwrap_or(0);
                        let mut diag = vec![0_i64; rows.min(cols).saturating_sub(usize::from(label == "diag_short"))];
                        let mut rank = 91;
                        let code = if name == "hermite_normal_form" {
                            extension_call!($which, detail; rm_expmath_hermite_normal_form, rm_expmath_hermite_normal_form_f32; a.as_mut_ptr(), a.len(), cols, &raw mut rank)
                        } else {
                            extension_call!($which, detail; rm_expmath_smith_normal_form, rm_expmath_smith_normal_form_f32; a.as_mut_ptr(), a.len(), cols, diag.as_mut_ptr(), diag.len(), &raw mut rank)
                        };
                        values.push(integer(rank));
                        values.extend(if name == "hermite_normal_form" { a } else { diag }.into_iter().map(integer));
                        code
                    }
                    "integer_kernel" | "solve_integer" => {
                        let (cols, rows, len) = (z(0), z(1), z(2));
                        let end = (3 + cols.saturating_mul(rows)).min(args.len());
                        let a: Vec<i64> = args[3..end].iter().map(|v| v.parse().unwrap()).collect();
                        let b: Vec<i64> = args[end..].iter().map(|v| v.parse().unwrap()).collect();
                        let mut out = vec![0_i64; len];
                        let mut count = 91;
                        let code = if name == "integer_kernel" {
                            extension_call!($which, detail; rm_expmath_integer_kernel, rm_expmath_integer_kernel_f32; a.as_ptr(), a.len(), cols, out.as_mut_ptr(), out.len(), &raw mut count)
                        } else {
                            extension_call!($which, detail; rm_expmath_solve_integer, rm_expmath_solve_integer_f32; a.as_ptr(), a.len(), cols, b.as_ptr(), b.len(), out.as_mut_ptr(), out.len())
                        };
                        if name == "integer_kernel" { values.push(integer(count)); }
                        values.extend(out.into_iter().map(integer));
                        code
                    }
                    _ => return extension_integer(name, raw, detail, matches!(stringify!($which), "wide")),
                };
                (code, values)
            }
        };
    }
    macro_rules! integer_runner {
        ($runner:ident, $which:ident) => {
            fn $runner(name: &str, raw: &str, detail: *mut Detail) -> (i32, Vec<Value>) {
                let args: Vec<_> = raw.split(',').collect();
                let i = |n: usize| args[n].parse::<i64>().unwrap();
                let u = |n: usize| args[n].parse::<u64>().unwrap();
                let z = |n: usize| args[n].parse::<usize>().unwrap();
                let w = |n: usize| args[n].parse::<u32>().unwrap();
                let mut values = Vec::new();
                let code = match name {
                    "quadratic_cf" => {
                        let mut terms = vec![0_i64; z(3)];
                        let (mut prefix, mut period) = (91, 91);
                        let code = extension_call!($which, detail; rm_expmath_quadratic_cf, rm_expmath_quadratic_cf_f32; i(0), i(1), u(2), terms.as_mut_ptr(), terms.len(), &raw mut prefix, &raw mut period);
                        values.extend([integer(prefix), integer(period)]);
                        values.extend(terms.into_iter().take(prefix + period).map(integer));
                        code
                    }
                    "pell_general" => {
                        let mut out = vec![0_u64; 2 * z(2)];
                        let mut count = 91;
                        let code = extension_call!($which, detail; rm_expmath_pell_general, rm_expmath_pell_general_f32; u(0), i(1), out.as_mut_ptr(), z(2), &raw mut count);
                        values.push(integer(count));
                        values.extend(out.into_iter().take(2 * count).map(integer));
                        code
                    }
                    "pell_negative" | "pell_nth" | "pell_general_next" => {
                        let (mut x, mut y) = (91_u64, 91_u64);
                        let code = match name {
                            "pell_negative" => extension_call!($which, detail; rm_expmath_pell_negative, rm_expmath_pell_negative_f32; u(0), &raw mut x, &raw mut y),
                            "pell_nth" => extension_call!($which, detail; rm_expmath_pell_nth, rm_expmath_pell_nth_f32; u(0), w(1), &raw mut x, &raw mut y),
                            _ => extension_call!($which, detail; rm_expmath_pell_general_next, rm_expmath_pell_general_next_f32; u(0), u(1), u(2), &raw mut x, &raw mut y),
                        };
                        values.extend([integer(x), integer(y)]);
                        code
                    }
                    "simplest_between" | "farey_neighbors" => {
                        let (mut p, mut q, mut r, mut s) = (91_i64, 91_u32, 91_i64, 91_u32);
                        let code = if name == "simplest_between" {
                            extension_call!($which, detail; rm_expmath_simplest_between, rm_expmath_simplest_between_f32; i(0), w(1), i(2), w(3), &raw mut p, &raw mut q)
                        } else {
                            extension_call!($which, detail; rm_expmath_farey_neighbors, rm_expmath_farey_neighbors_f32; i(0), w(1), w(2), &raw mut p, &raw mut q, &raw mut r, &raw mut s)
                        };
                        values.extend([integer(p), integer(q)]);
                        if name == "farey_neighbors" { values.extend([integer(r), integer(s)]); }
                        code
                    }
                    _ => panic!("unknown extension {name}"),
                };
                (code, values)
            }
        };
    }
    integer_runner!(integer64, wide);
    integer_runner!(integer32, narrow);
    fn extension_integer(
        name: &str,
        raw: &str,
        detail: *mut Detail,
        wide: bool,
    ) -> (i32, Vec<Value>) {
        if wide {
            integer64(name, raw, detail)
        } else {
            integer32(name, raw, detail)
        }
    }
    extension_runner!(extension64, f64, wide);
    extension_runner!(extension32, f32, narrow);

    fn detail_text(text: &[c_char]) -> String {
        text.iter()
            .take_while(|&&v| v != 0)
            .map(|v| char::from(v.to_ne_bytes()[0]))
            .collect()
    }
    fn check_extension_detail(name: &str, error: &str, code: i32, d: &Detail) {
        let field = error
            .strip_prefix("invalid:")
            .or_else(|| error.strip_prefix("InvalidInput:"));
        let want = if error == "-" {
            0
        } else if let Some(field) = field {
            let position = extension_parameters(name)
                .iter()
                .position(|&p| p == field)
                .unwrap();
            1 + 256 * (i32::try_from(position).unwrap() + 1)
        } else {
            assert!(matches!(error, "no_value" | "NoValue"), "{error}");
            2
        };
        assert_eq!(code, want, "{name} {error}");
        assert_eq!(d.code, want);
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        assert_eq!(detail_text(&d.field), field.unwrap_or(""));
        if code == 0 {
            assert_eq!(*d, detail(0));
        } else {
            assert_ne!(detail_text(&d.reason), "");
        }
    }

    fn check_extension_values(
        name: &str,
        f: &[&str],
        expected: &str,
        index: Option<usize>,
        values: &[Value],
        wide: bool,
    ) {
        if name.starts_with("series_") {
            let Value::Real(y) = values[index.unwrap()] else {
                panic!("expected float")
            };
            let o: f64 = expected.parse().unwrap();
            let scale: f64 = f[6].parse().unwrap();
            let k: f64 = f[7].parse().unwrap();
            let x: f64 = f[8].parse().unwrap();
            let eps = if wide {
                f64::EPSILON
            } else {
                f64::from(f32::EPSILON)
            };
            let bound = k * eps * scale;
            assert!((y - o).abs() <= bound, "O: {f:?} got {y}");
            assert!((y - x).abs() <= bound + (x - o).abs(), "X: {f:?} got {y}");
        } else {
            let want: Vec<_> = expected
                .split(',')
                .map(|v| Value::Integer(v.parse().unwrap()))
                .collect();
            if let Some(index) = index {
                assert_eq!(values[index], want[0], "{f:?}");
            } else {
                assert_eq!(values, want.as_slice(), "{f:?}");
            }
        }
    }
    /// Independently generated fixtures, including both integer aliases and both series precisions.
    #[test]
    fn extensions_independent_replay() {
        let files = [
            include_str!("../../tests/data/farey.tsv"),
            include_str!("../../tests/data/normal_forms.tsv"),
            include_str!("../../tests/data/kernel.tsv"),
            include_str!("../../tests/data/quadratic_cf.tsv"),
            include_str!("../../tests/data/pell_general.tsv"),
        ];
        for wide in [true, false] {
            let run = if wide { extension64 } else { extension32 };
            let mut d = detail(0x5a);
            let mut covered = std::collections::BTreeMap::<&str, [usize; 3]>::new();
            let series = if wide {
                include_str!("../../tests/data/series.tsv")
            } else {
                include_str!("../../tests/data/series_f32.tsv")
            };
            for text in files.into_iter().chain([series]) {
                for line in text
                    .lines()
                    .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
                {
                    let f: Vec<_> = line.split('\t').collect();
                    let (name, label, args) = (f[0], f[1], f[2]);
                    let (error, expected, index) = match f.len() {
                        9 => (
                            f[4].to_string(),
                            f[5].to_string(),
                            Some(f[3].parse::<usize>().unwrap()),
                        ),
                        5 => (f[3].to_string(), f[4].to_string(), None),
                        4 => {
                            if let Some(field) = f[3].strip_prefix("error:") {
                                (format!("invalid:{field}"), "-".into(), None)
                            } else {
                                ("-".into(), f[3].replace(['/', ' '], ","), None)
                            }
                        }
                        _ => panic!("bad fixture {line}"),
                    };
                    // Reuse the same detail record: every success following an error must clear it.
                    let (code, values) = run(name, label, args, &raw mut d);
                    check_extension_detail(name, &error, code, &d);
                    let (null_code, null_values) = run(name, label, args, ptr::null_mut());
                    assert_eq!((null_code, &null_values), (code, &values), "{line}");
                    let counts = covered.entry(name).or_default();
                    counts[usize::from(code != 0)] += 1;
                    if code != 0 {
                        continue;
                    }
                    check_extension_values(name, &f, &expected, index, &values, wide);
                    if name.starts_with("series_") {
                        counts[2] += 1;
                    }
                }
            }
            assert_eq!(covered.len(), 14);
            for (name, counts) in covered {
                assert!(counts[0] > 0 && counts[1] > 0, "{name}: {counts:?}");
                if name.starts_with("series_") {
                    assert!(counts[2] > 0);
                }
            }
        }
    }
    #[test]
    fn extensions_fresh_points_after_error() {
        let mut covered = std::collections::BTreeSet::new();
        for line in include_str!("../../tests/sverif/generated/fresh_points.tsv")
            .lines()
            .filter(|s| !s.starts_with('#'))
        {
            let f: Vec<_> = line.split('\t').collect();
            let (wide, name) = (f[0] == "f64", f[1]);
            if !matches!(
                name,
                "series_reciprocal"
                    | "series_exp"
                    | "series_log"
                    | "hermite_normal_form"
                    | "smith_normal_form"
                    | "integer_kernel"
                    | "solve_integer"
                    | "quadratic_cf"
                    | "pell_general"
                    | "pell_general_next"
                    | "pell_negative"
                    | "pell_nth"
                    | "simplest_between"
                    | "farey_neighbors"
            ) {
                continue;
            }
            let mut args: Vec<_> = f[2..9]
                .iter()
                .filter(|&&v| v != "-")
                .map(|v| (*v).to_string())
                .collect();
            if name.starts_with("series_") {
                args.insert(0, args.len().to_string());
            }
            if matches!(name, "integer_kernel" | "solve_integer") {
                args.insert(1, "2".into());
                args.insert(2, if name == "integer_kernel" { "6" } else { "4" }.into());
            }
            let run = if wide { extension64 } else { extension32 };
            let mut d = detail(0x5a);
            let (code, _) = run("series_log", "error", "1,-1", &raw mut d);
            check_extension_detail("series_log", "invalid:f", code, &d);
            let (code, values) = run(name, "fresh", &args.join(","), &raw mut d);
            check_extension_detail(name, "-", code, &d);
            let expected: Vec<_> = f[9].split(',').collect();
            assert_eq!(values.len(), expected.len(), "{line}");
            let bound = f[11].parse::<f64>().unwrap()
                * f[10].parse::<f64>().unwrap()
                * if wide {
                    f64::EPSILON
                } else {
                    f64::from(f32::EPSILON)
                };
            for (actual, expected) in values.iter().zip(expected) {
                match actual {
                    Value::Integer(n) => {
                        assert_eq!(*n, expected.parse::<i128>().unwrap(), "{line}");
                    }
                    Value::Real(y) => assert!(
                        (y - expected.parse::<f64>().unwrap()).abs() <= bound,
                        "{line}: {y}"
                    ),
                }
            }
            covered.insert((wide, name));
        }
        assert_eq!(covered.len(), 28);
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
