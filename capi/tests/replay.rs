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
        fn size(&self, i: usize) -> usize {
            self.number(i)
        }
        fn int(&self, i: usize) -> i64 {
            self.number(i)
        }
        fn uint(&self, i: usize) -> u64 {
            self.number(i)
        }
        fn iterations(&self) -> u32 {
            u32::try_from(self.uint(1)).unwrap_or(0)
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
            (start..self.args.len()).map(|i| self.int(i)).collect()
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
    // Independent C argument positions; length parameters account for the gaps.
    fn parameters(function: &str) -> &'static [&'static str] {
        match function {
            "constant" => &["c", "out"],
            "constant_dd" => &["c", "out_hi", "out_lo"],
            "cf_terms" => &["x", "terms", "terms_len", "out_n", "out_complete"],
            "convergents" => &["terms", "terms_len", "p", "p_len", "q", "q_len"],
            "cf_value" => &["terms", "terms_len", "out"],
            "best_rational" => &["x", "max_den", "out_p", "out_q"],
            "rational_within" => &["x", "tol", "out_p", "out_q"],
            "sqrt_cf" => &["n", "terms", "terms_len", "out_a0", "out_period"],
            "pell" => &["n", "out_x", "out_y"],
            "pade" => &[
                "c", "c_len", "num", "num_len", "den", "den_len", "work", "work_len",
            ],
            "pade_eval" => &["num", "num_len", "den", "den_len", "x", "out"],
            "pslq" => &[
                "x",
                "x_len",
                "max_coeff",
                "max_iter",
                "rel",
                "rel_len",
                "out",
            ],
            "lll_reduce" => &["basis", "basis_len", "dim", "out"],
            "find_poly" => &["x", "max_coeff", "max_iter", "coeffs", "coeffs_len"],
            "identify_linear" => &[
                "x",
                "basis",
                "basis_len",
                "max_coeff",
                "max_iter",
                "coeffs",
                "coeffs_len",
            ],
            _ => panic!("uncovered function"),
        }
    }
    fn expected_code(function: &str, error: &Error) -> (i32, String) {
        let kind = match error {
            Error::InvalidInput { .. } => 1,
            Error::NoValue { .. } => 2,
            _ => 5,
        };
        match error {
            Error::InvalidInput { name, .. } => {
                let position = match (function, *name) {
                    (
                        "cf_terms" | "best_rational" | "rational_within" | "identify_linear"
                        | "find_poly",
                        "x",
                    )
                    | ("convergents" | "cf_value", "terms")
                    | ("pell", "n")
                    | ("pade", "c")
                    | ("pade_eval", "num")
                    | ("pslq", "x")
                    | ("lll_reduce", "basis") => 0,
                    ("cf_terms", "terms")
                    | ("best_rational", "max_den")
                    | ("rational_within", "tol")
                    | ("find_poly", "max_coeff")
                    | ("identify_linear", "basis") => 1,
                    ("convergents", "p")
                    | ("pade", "num")
                    | ("pade_eval", "den")
                    | ("pslq", "max_coeff")
                    | ("lll_reduce", "dim") => 2,
                    ("find_poly", "coeffs") | ("identify_linear", "max_coeff") => 3,
                    ("convergents", "q")
                    | ("pade", "den")
                    | ("pade_eval", "x")
                    | ("pslq", "rel") => 4,
                    ("identify_linear", "coeffs") => 5,
                    ("pade", "work") => 6,
                    _ => panic!("missing error position: {function} {name}"),
                };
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
    fn detail_bits(d: Detail) -> Vec<i128> {
        let mut bits = vec![
            i128::from(d.code),
            i128::from(d.set),
            i128::from(d.expected),
            i128::from(d.found),
            i128::from(d.index),
            i128::from(d.expected_value.to_bits()),
            i128::from(d.found_value.to_bits()),
        ];
        bits.extend(d.field.into_iter().chain(d.reason).map(i128::from));
        bits
    }
    #[derive(Clone, Debug)]
    struct State<T> {
        a: Vec<T>,
        b: Vec<T>,
        w: Vec<T>,
        input: Vec<T>,
        p: Vec<i64>,
        q: Vec<i64>,
        terms: Vec<i64>,
        unsigned: Vec<u64>,
        out: T,
        hi: f64,
        lo: f64,
        n: usize,
        complete: i32,
        p_out: i64,
        q_out: u32,
        u: u64,
        v: u64,
        count: u32,
    }
    impl<T: Float> State<T> {
        fn new(c: &Case<'_>) -> Self {
            let mut s = Self {
                a: vec![],
                b: vec![],
                w: vec![],
                input: vec![],
                p: vec![],
                q: vec![],
                terms: vec![],
                unsigned: vec![],
                out: T::from(91),
                hi: 91.0,
                lo: 91.0,
                n: 91,
                complete: 91,
                p_out: 91,
                q_out: 91,
                u: 91,
                v: 91,
                count: 91,
            };
            match c.function {
                "cf_terms" => s.p = vec![91; c.size(1)],
                "convergents" => {
                    s.terms = c.ints(2);
                    s.p = vec![91; c.size(0)];
                    s.q = vec![91; c.size(1)];
                }
                "cf_value" => s.terms = c.ints(0),
                "sqrt_cf" => s.unsigned = vec![91; c.size(1)],
                "pade" => {
                    s.input = c.floats(3, c.args.len());
                    s.a = vec![T::from(91); c.size(0) + 1];
                    s.b = vec![T::from(91); c.size(1) + 1];
                    s.w = vec![T::from(91); c.size(2)];
                }
                "pade_eval" => {
                    s.a = c.floats(2, 3 + c.size(0));
                    s.b = c.floats(3 + c.size(0), 4 + c.size(0) + c.size(1));
                }
                "pslq" => {
                    s.input = c.floats(2, c.args.len());
                    s.p = vec![91; s.input.len() - usize::from(c.label == "short_rel")];
                }
                "lll_reduce" => s.p = c.ints(1),
                "find_poly" => s.p = vec![91; c.size(2) + 1],
                "identify_linear" => {
                    s.input = c.floats(4, c.args.len());
                    s.p = vec![91; c.size(2)];
                }
                _ => {}
            }
            s
        }
        fn bits(&self) -> Vec<i128> {
            let mut bits = vec![
                i128::from(self.out.to_f64().to_bits()),
                i128::from(self.hi.to_bits()),
                i128::from(self.lo.to_bits()),
                i128::try_from(self.n).unwrap(),
                i128::from(self.complete),
                i128::from(self.p_out),
                i128::from(self.q_out),
                i128::from(self.u),
                i128::from(self.v),
                i128::from(self.count),
            ];
            bits.extend(
                self.a
                    .iter()
                    .chain(&self.b)
                    .chain(&self.w)
                    .chain(&self.input)
                    .map(|v| i128::from(v.to_f64().to_bits())),
            );
            bits.extend(
                self.p
                    .iter()
                    .chain(&self.q)
                    .chain(&self.terms)
                    .map(|v| i128::from(*v)),
            );
            bits.extend(self.unsigned.iter().map(|v| i128::from(*v)));
            bits
        }
    }
    #[derive(Debug, PartialEq)]
    struct Outcome {
        code: i32,
        bits: Vec<i128>,
        detail: Vec<i128>,
    }
    fn compare<T: Float>(
        case: &Case<'_>,
        core: impl Fn(&mut State<T>) -> Result<(), Error>,
        call: impl Fn(&mut State<T>, *mut Detail) -> i32,
    ) -> Result<Outcome, String> {
        let start = State::new(case);
        let mut expected = start.clone();
        let result = core(&mut expected);
        let (code, error, expected_detail) =
            result
                .as_ref()
                .err()
                .map_or((0, "-".into(), detail(0)), |e| {
                    let (code, error) = expected_code(case.function, e);
                    (
                        code,
                        error,
                        c::fault_of(e, parameters(case.function)).detail(),
                    )
                });
        let mut actual = start.clone();
        let mut d = detail(0x5a);
        let outcome = Outcome {
            code: call(&mut actual, &raw mut d),
            bits: actual.bits(),
            detail: detail_bits(d),
        };
        let wanted = Outcome {
            code,
            bits: expected.bits(),
            detail: detail_bits(expected_detail),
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
        ($t:ty, $which:ident, $case:ident, $core:path, $wide:path, $narrow:path, $s:ident, $expr:expr, ($($arg:expr),*), $v:pat, $write:block) => {{
            use $core as core_fn;
            compare::<$t>($case, |$s| { let $v = $expr; $write; Ok(()) }, |$s, d| {
                // SAFETY: live, aligned, disjoint owned buffers and scalars; empty vectors are non-null.
                unsafe { select!($which, $wide, $narrow)($($arg),*, d) }
            })
        }};
    }
    macro_rules! runner {
        ($name:ident, $t:ty, $which:ident) => {
            fn $name(case: &Case<'_>) -> Result<Outcome, String> {
                match case.function {
                    "constant" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::constants::constant,
                        c::rm_expmath_constant,
                        c::rm_expmath_constant_f32,
                        s,
                        core_fn(Constant::ALL[case.size(0)]),
                        (i32::try_from(case.size(0)).unwrap(), &raw mut s.out),
                        v,
                        {
                            s.out = v;
                        }
                    ),
                    "constant_dd" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::constants::constant_dd,
                        c::rm_expmath_constant_dd,
                        c::rm_expmath_constant_dd,
                        s,
                        core_fn(Constant::ALL[case.size(0)]),
                        (
                            i32::try_from(case.size(0)).unwrap(),
                            &raw mut s.hi,
                            &raw mut s.lo
                        ),
                        (hi, lo),
                        {
                            s.hi = hi;
                            s.lo = lo;
                        }
                    ),
                    "cf_terms" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::contfrac::cf_terms,
                        c::rm_expmath_cf_terms,
                        c::rm_expmath_cf_terms_f32,
                        s,
                        core_fn(case.arg::<$t>(0), &mut s.p)?,
                        (
                            case.arg::<$t>(0),
                            s.p.as_mut_ptr(),
                            s.p.len(),
                            &raw mut s.n,
                            &raw mut s.complete
                        ),
                        (n, b),
                        {
                            s.n = n;
                            s.complete = i32::from(b);
                        }
                    ),
                    "convergents" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::contfrac::convergents,
                        c::rm_expmath_convergents,
                        c::rm_expmath_convergents,
                        s,
                        core_fn(&s.terms, &mut s.p, &mut s.q)?,
                        (
                            s.terms.as_ptr(),
                            s.terms.len(),
                            s.p.as_mut_ptr(),
                            s.p.len(),
                            s.q.as_mut_ptr(),
                            s.q.len()
                        ),
                        (),
                        {}
                    ),
                    "cf_value" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::contfrac::cf_value,
                        c::rm_expmath_cf_value,
                        c::rm_expmath_cf_value_f32,
                        s,
                        core_fn(&s.terms)?,
                        (s.terms.as_ptr(), s.terms.len(), &raw mut s.out),
                        v,
                        {
                            s.out = v;
                        }
                    ),
                    "best_rational" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::rational::best_rational,
                        c::rm_expmath_best_rational,
                        c::rm_expmath_best_rational_f32,
                        s,
                        core_fn(case.arg::<$t>(0), u32::try_from(case.uint(1)).unwrap_or(0))?,
                        (
                            case.arg::<$t>(0),
                            u32::try_from(case.uint(1)).unwrap_or(0),
                            &raw mut s.p_out,
                            &raw mut s.q_out
                        ),
                        (p, q),
                        {
                            s.p_out = p;
                            s.q_out = q;
                        }
                    ),
                    "rational_within" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::rational::rational_within,
                        c::rm_expmath_rational_within,
                        c::rm_expmath_rational_within_f32,
                        s,
                        core_fn(case.arg::<$t>(0), case.arg::<$t>(1))?,
                        (
                            case.arg::<$t>(0),
                            case.arg::<$t>(1),
                            &raw mut s.p_out,
                            &raw mut s.q_out
                        ),
                        (p, q),
                        {
                            s.p_out = p;
                            s.q_out = q;
                        }
                    ),
                    "sqrt_cf" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::quadratic::sqrt_cf,
                        c::rm_expmath_sqrt_cf,
                        c::rm_expmath_sqrt_cf,
                        s,
                        core_fn(case.uint(0), &mut s.unsigned),
                        (
                            case.uint(0),
                            s.unsigned.as_mut_ptr(),
                            s.unsigned.len(),
                            &raw mut s.u,
                            &raw mut s.n
                        ),
                        (a, n),
                        {
                            s.u = a;
                            s.n = n;
                        }
                    ),
                    "pell" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::quadratic::pell,
                        c::rm_expmath_pell,
                        c::rm_expmath_pell,
                        s,
                        core_fn(case.uint(0))?,
                        (case.uint(0), &raw mut s.u, &raw mut s.v),
                        (u, v),
                        {
                            s.u = u;
                            s.v = v;
                        }
                    ),
                    "pade" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::pade::pade,
                        c::rm_expmath_pade,
                        c::rm_expmath_pade_f32,
                        s,
                        core_fn(&s.input, &mut s.a, &mut s.b, &mut s.w)?,
                        (
                            s.input.as_ptr(),
                            s.input.len(),
                            s.a.as_mut_ptr(),
                            s.a.len(),
                            s.b.as_mut_ptr(),
                            s.b.len(),
                            s.w.as_mut_ptr(),
                            s.w.len()
                        ),
                        (),
                        {}
                    ),
                    "pade_eval" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::pade::pade_eval,
                        c::rm_expmath_pade_eval,
                        c::rm_expmath_pade_eval_f32,
                        s,
                        core_fn(&s.a, &s.b, case.arg::<$t>(4 + case.size(0) + case.size(1)))?,
                        (
                            s.a.as_ptr(),
                            s.a.len(),
                            s.b.as_ptr(),
                            s.b.len(),
                            case.arg::<$t>(4 + case.size(0) + case.size(1)),
                            &raw mut s.out
                        ),
                        v,
                        {
                            s.out = v;
                        }
                    ),
                    "pslq" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::pslq::pslq,
                        c::rm_expmath_pslq,
                        c::rm_expmath_pslq_f32,
                        s,
                        core_fn(&s.input, case.int(0), case.iterations(), &mut s.p)?,
                        (
                            s.input.as_ptr(),
                            s.input.len(),
                            case.int(0),
                            case.iterations(),
                            s.p.as_mut_ptr(),
                            s.p.len(),
                            &raw mut s.count
                        ),
                        v,
                        {
                            s.count = v;
                        }
                    ),
                    "lll_reduce" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::lll::lll_reduce,
                        c::rm_expmath_lll_reduce,
                        c::rm_expmath_lll_reduce,
                        s,
                        core_fn(&mut s.p, case.size(0))?,
                        (s.p.as_mut_ptr(), s.p.len(), case.size(0), &raw mut s.count),
                        v,
                        {
                            s.count = v;
                        }
                    ),
                    "find_poly" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::identify::find_poly,
                        c::rm_expmath_find_poly,
                        c::rm_expmath_find_poly_f32,
                        s,
                        core_fn(case.arg::<$t>(3), case.int(0), case.iterations(), &mut s.p)?,
                        (
                            case.arg::<$t>(3),
                            case.int(0),
                            case.iterations(),
                            s.p.as_mut_ptr(),
                            s.p.len()
                        ),
                        (),
                        {}
                    ),
                    "identify_linear" => row!(
                        $t,
                        $which,
                        case,
                        ricemath_expmath::identify::identify_linear,
                        c::rm_expmath_identify_linear,
                        c::rm_expmath_identify_linear_f32,
                        s,
                        core_fn(
                            case.arg::<$t>(3),
                            &s.input,
                            case.int(0),
                            case.iterations(),
                            &mut s.p
                        )?,
                        (
                            case.arg::<$t>(3),
                            s.input.as_ptr(),
                            s.input.len(),
                            case.int(0),
                            case.iterations(),
                            s.p.as_mut_ptr(),
                            s.p.len()
                        ),
                        (),
                        {}
                    ),
                    _ => panic!("uncovered function"),
                }
            }
        };
    }
    runner!(run64, f64, wide);
    runner!(run32, f32, narrow);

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
        assert!(
            failures.is_empty(),
            "{} differences:\n{}",
            failures.len(),
            failures
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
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
