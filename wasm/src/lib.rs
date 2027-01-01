//! WebAssembly boundary: one numbered call over lists of f64, with a plain C ABI and no import.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_expmath::{Error, Float, contfrac, identify, lll, pade, pslq, quadratic, rational};
use ricemath_expmath_capi::{RmExpmathErrorDetail, fault_of};

/// Status of a call that the module refused before the core ran.
pub const RM_EXPMATH_WASM_BAD_CALL: i32 = 100;
const MAX_LIST: usize = 16_777_216;
const BAD: Fault = Fault::BadCall("wrong argument count or value");

/// Function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 27] = [
    c"cf_terms",
    c"convergents",
    c"cf_value",
    c"lll_reduce",
    c"hermite_normal_form",
    c"smith_normal_form",
    c"integer_kernel",
    c"solve_integer",
    c"pade",
    c"pade_eval",
    c"series_reciprocal",
    c"series_exp",
    c"series_log",
    c"pslq",
    c"find_poly",
    c"identify_linear",
    c"sqrt_cf",
    c"pell",
    c"quadratic_cf",
    c"pell_negative",
    c"pell_nth",
    c"pell_general",
    c"pell_general_next",
    c"farey_neighbors",
    c"simplest_between",
    c"best_rational",
    c"rational_within",
];
/// Rust parameter names per function, for the position part of a core error code.
const PARAMS: [&[&str]; 27] = [
    &["x", "terms"],
    &["terms", "p", "q"],
    &["terms"],
    &["basis", "dim"],
    &["a", "cols"],
    &["a", "cols", "diag"],
    &["a", "cols", "kernel"],
    &["a", "cols", "b", "x"],
    &["c", "num", "den", "work"],
    &["num", "den", "x"],
    &["f", "out"],
    &["f", "out"],
    &["f", "out"],
    &["x", "max_coeff", "max_iter", "rel"],
    &["x", "max_coeff", "max_iter", "coeffs"],
    &["x", "basis", "max_coeff", "max_iter", "coeffs"],
    &["n", "terms"],
    &["n"],
    &["p", "q", "d", "terms"],
    &["n"],
    &["n", "k"],
    &["n", "c", "out"],
    &["n", "x", "y"],
    &["p", "q", "n"],
    &["p1", "q1", "p2", "q2"],
    &["x", "max_den"],
    &["x", "tol"],
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The function number, the argument count or a count value is wrong.
    BadCall(&'static str),
    /// The core function returned this error.
    Core(Error),
}
impl From<Error> for Fault {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
type Res = Result<(), Fault>;

struct Args<'a>(&'a [f64]);
impl<'a> Args<'a> {
    fn next(&mut self) -> Result<f64, Fault> {
        let (v, rest) = self.0.split_first().ok_or(BAD)?;
        self.0 = rest;
        Ok(*v)
    }
    fn float<T: Float>(&mut self) -> Result<T, Fault> {
        Ok(T::from_f64(self.next()?))
    }
    fn i64(&mut self) -> Result<i64, Fault> {
        Ok(i64::from_ne_bytes(self.next()?.to_bits().to_ne_bytes()))
    }
    fn u64(&mut self) -> Result<u64, Fault> {
        Ok(self.next()?.to_bits())
    }
    fn u32(&mut self) -> Result<u32, Fault> {
        let v = self.next()?;
        let i = v.round_to_i64().ok_or(BAD)?;
        if f64::from_i64(i).to_bits() != v.to_bits() && i != 0 {
            return Err(BAD);
        }
        u32::try_from(i).map_err(|_| BAD)
    }
    fn size(&mut self) -> Result<usize, Fault> {
        let n = usize::try_from(self.u32()?).map_err(|_| BAD)?;
        if n > MAX_LIST { Err(BAD) } else { Ok(n) }
    }
    fn rest(&mut self) -> &'a [f64] {
        core::mem::take(&mut self.0)
    }
    fn take(&mut self, n: usize) -> Result<&'a [f64], Fault> {
        let (a, b) = self.0.split_at_checked(n).ok_or(BAD)?;
        self.0 = b;
        Ok(a)
    }
    fn done(&self) -> Res {
        if self.0.is_empty() { Ok(()) } else { Err(BAD) }
    }
}
fn floats<T: Float>(s: &[f64]) -> Vec<T> {
    s.iter().map(|v| T::from_f64(*v)).collect()
}
fn ints(s: &[f64]) -> Vec<i64> {
    s.iter()
        .map(|v| i64::from_ne_bytes(v.to_bits().to_ne_bytes()))
        .collect()
}
fn num(n: usize) -> f64 {
    u32::try_from(n).map_or(0.0, f64::from)
}
fn pi(out: &mut Vec<f64>, v: &[i64]) {
    out.extend(
        v.iter()
            .map(|i| f64::from_bits(u64::from_ne_bytes(i.to_ne_bytes()))),
    );
}
fn pu(out: &mut Vec<f64>, v: &[u64]) {
    out.extend(v.iter().map(|u| f64::from_bits(*u)));
}
fn pf<T: Float>(out: &mut Vec<f64>, v: &[T]) {
    out.extend(v.iter().map(|t| t.to_f64()));
}
fn pair(out: &mut Vec<f64>, (x, y): (u64, u64)) {
    pu(out, &[x, y]);
}
fn frac(out: &mut Vec<f64>, (p, q): (i64, u32)) {
    pi(out, &[p]);
    out.push(f64::from(q));
}

fn cf_terms<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (x, n) = (a.float::<T>()?, a.size()?);
    a.done()?;
    let mut t = vec![0_i64; n];
    let (k, c) = contfrac::cf_terms(x, &mut t)?;
    out.extend([num(k), f64::from(u8::from(c))]);
    pi(out, &t);
    Ok(())
}
fn convergents(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let t = ints(a.rest());
    let (mut p, mut q) = (vec![0_i64; t.len()], vec![0_i64; t.len()]);
    contfrac::convergents(&t, &mut p, &mut q)?;
    pi(out, &p);
    pi(out, &q);
    Ok(())
}
fn cf_value<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    pf(out, &[contfrac::cf_value::<T>(&ints(a.rest()))?]);
    Ok(())
}
fn lll_reduce(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let dim = a.size()?;
    let mut b = ints(a.rest());
    out.push(f64::from(lll::lll_reduce(&mut b, dim)?));
    pi(out, &b);
    Ok(())
}
fn hermite(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let cols = a.size()?;
    let mut m = ints(a.rest());
    out.push(num(lll::hermite_normal_form(&mut m, cols)?));
    pi(out, &m);
    Ok(())
}
fn smith(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (cols, dl) = (a.size()?, a.size()?);
    let mut m = ints(a.rest());
    let mut d = vec![0_i64; dl];
    out.push(num(lll::smith_normal_form(&mut m, cols, &mut d)?));
    pi(out, &d);
    pi(out, &m);
    Ok(())
}
fn kernel(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (cols, kl) = (a.size()?, a.size()?);
    let m = ints(a.rest());
    let mut k = vec![0_i64; kl];
    out.push(num(lll::integer_kernel(&m, cols, &mut k)?));
    pi(out, &k);
    Ok(())
}
fn solve(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (cols, bl, xl) = (a.size()?, a.size()?, a.size()?);
    let m = ints(a.take(a.0.len().checked_sub(bl).ok_or(BAD)?)?);
    let b = ints(a.rest());
    let mut x = vec![0_i64; xl];
    lll::solve_integer(&m, cols, &b, &mut x)?;
    pi(out, &x);
    Ok(())
}
fn pade_fn<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (nl, dl, wl) = (a.size()?, a.size()?, a.size()?);
    let c = floats::<T>(a.rest());
    let z = T::from_f64(0.0);
    let (mut n, mut d, mut w) = (vec![z; nl], vec![z; dl], vec![z; wl]);
    pade(&c, &mut n, &mut d, &mut w)?;
    pf(out, &n);
    pf(out, &d);
    Ok(())
}
fn pade_eval<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (x, nl) = (a.float::<T>()?, a.size()?);
    let n = floats::<T>(a.take(nl)?);
    pf(out, &[pade::pade_eval(&n, &floats::<T>(a.rest()), x)?]);
    Ok(())
}
fn series<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>, f: fn(&[T], &mut [T]) -> Res2) -> Res {
    let s = floats::<T>(a.rest());
    let mut o = vec![T::from_f64(0.0); s.len()];
    f(&s, &mut o)?;
    pf(out, &o);
    Ok(())
}
type Res2 = Result<(), Error>;
fn pslq_fn<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (mc, mi) = (a.i64()?, a.u32()?);
    let x = floats::<T>(a.rest());
    let mut rel = vec![0_i64; x.len()];
    out.push(f64::from(pslq(&x, mc, mi, &mut rel)?));
    pi(out, &rel);
    Ok(())
}
fn find_poly<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (x, mc, mi, cl) = (a.float::<T>()?, a.i64()?, a.u32()?, a.size()?);
    a.done()?;
    let mut c = vec![0_i64; cl];
    identify::find_poly(x, mc, mi, &mut c)?;
    pi(out, &c);
    Ok(())
}
fn identify_linear<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (x, mc, mi) = (a.float::<T>()?, a.i64()?, a.u32()?);
    let b = floats::<T>(a.rest());
    let mut c = vec![0_i64; b.len() + 1];
    identify::identify_linear(x, &b, mc, mi, &mut c)?;
    pi(out, &c);
    Ok(())
}
fn sqrt_cf(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, tl) = (a.u64()?, a.size()?);
    a.done()?;
    let mut t = vec![0_u64; tl];
    let (a0, period) = quadratic::sqrt_cf(n, &mut t);
    pu(out, &[a0]);
    out.push(num(period));
    pu(out, &t);
    Ok(())
}
fn pell_like(a: &mut Args<'_>, out: &mut Vec<f64>, f: fn(u64) -> Result<(u64, u64), Error>) -> Res {
    let n = a.u64()?;
    a.done()?;
    pair(out, f(n)?);
    Ok(())
}
fn quadratic_cf(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (p, q, d, tl) = (a.i64()?, a.i64()?, a.u64()?, a.size()?);
    a.done()?;
    let mut t = vec![0_i64; tl];
    let (k, period) = quadratic::quadratic_cf(p, q, d, &mut t)?;
    out.extend([num(k), num(period)]);
    pi(out, &t);
    Ok(())
}
fn pell_nth(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, k) = (a.u64()?, a.u32()?);
    a.done()?;
    pair(out, quadratic::pell_nth(n, k)?);
    Ok(())
}
fn pell_general(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, c, ol) = (a.u64()?, a.i64()?, a.size()?);
    a.done()?;
    let mut o = vec![(0_u64, 0_u64); ol];
    out.push(num(quadratic::pell_general(n, c, &mut o)?));
    for p in o {
        pair(out, p);
    }
    Ok(())
}
fn pell_next(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, x, y) = (a.u64()?, a.u64()?, a.u64()?);
    a.done()?;
    pair(out, quadratic::pell_general_next(n, x, y)?);
    Ok(())
}
fn farey(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (p, q, n) = (a.i64()?, a.u32()?, a.u32()?);
    a.done()?;
    let (l, r) = rational::farey_neighbors(p, q, n)?;
    frac(out, l);
    frac(out, r);
    Ok(())
}
fn simplest(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (p1, q1, p2, q2) = (a.i64()?, a.u32()?, a.i64()?, a.u32()?);
    a.done()?;
    frac(out, rational::simplest_between(p1, q1, p2, q2)?);
    Ok(())
}
fn best<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (x, m) = (a.float::<T>()?, a.u32()?);
    a.done()?;
    frac(out, rational::best_rational(x, m)?);
    Ok(())
}
fn within<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (x, tol) = (a.float::<T>()?, a.float::<T>()?);
    a.done()?;
    frac(out, rational::rational_within(x, tol)?);
    Ok(())
}

/// Call function number `function` with the float arguments rounded to `T`; write the result list.
///
/// # Errors
/// `BadCall` for an unknown number, a wrong argument count or a list above 16777216 values;
/// `Core` for an error of the core function. The result list is empty after an error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_LIST {
        return Err(BAD);
    }
    let a = &mut Args(args);
    let r = match function {
        0 => cf_terms::<T>(a, out),
        1 => convergents(a, out),
        2 => cf_value::<T>(a, out),
        3 => lll_reduce(a, out),
        4 => hermite(a, out),
        5 => smith(a, out),
        6 => kernel(a, out),
        7 => solve(a, out),
        8 => pade_fn::<T>(a, out),
        9 => pade_eval::<T>(a, out),
        10 => series(a, out, pade::series_reciprocal::<T>),
        11 => series(a, out, pade::series_exp::<T>),
        12 => series(a, out, pade::series_log::<T>),
        13 => pslq_fn::<T>(a, out),
        14 => find_poly::<T>(a, out),
        15 => identify_linear::<T>(a, out),
        16 => sqrt_cf(a, out),
        17 => pell_like(a, out, quadratic::pell),
        18 => quadratic_cf(a, out),
        19 => pell_like(a, out, quadratic::pell_negative),
        20 => pell_nth(a, out),
        21 => pell_general(a, out),
        22 => pell_next(a, out),
        23 => farey(a, out),
        24 => simplest(a, out),
        25 => best::<T>(a, out),
        26 => within::<T>(a, out),
        _ => Err(Fault::BadCall("unknown function number")),
    };
    if r.is_err() {
        out.clear();
    }
    r
}

struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: RmExpmathErrorDetail,
}
thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State {
        args: Vec::new(),
        out: Vec::new(),
        detail: RmExpmathErrorDetail {
            code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
            found_value: 0.0, field: [0; 32], reason: [0; 128],
        },
    }) };
}
fn with_state<R>(default: R, f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| s.try_borrow_mut().map_or(default, |mut g| f(&mut g)))
}
fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn run<T: Float>(function: u32) -> i32 {
    with_state(RM_EXPMATH_WASM_BAD_CALL, |s| {
        let outcome = call::<T>(function, &s.args, &mut s.out);
        s.detail = match outcome {
            Ok(()) => {
                // A successful call clears the caller-visible detail from a previous failure.
                let detail = &mut s.detail;
                detail.code = 0;
                detail.set = 0;
                detail.expected = 0;
                detail.found = 0;
                detail.index = 0;
                detail.expected_value = 0.0;
                detail.found_value = 0.0;
                detail.field.fill(0);
                detail.reason.fill(0);
                return 0;
            }
            Err(Fault::BadCall(reason)) => {
                let mut d = fault_of(&Error::NoValue { reason }, &[]).detail();
                d.code = RM_EXPMATH_WASM_BAD_CALL;
                d
            }
            Err(Fault::Core(e)) => {
                let names = usize::try_from(function).ok().and_then(|i| PARAMS.get(i));
                fault_of(&e, names.copied().unwrap_or(&[])).detail()
            }
        };
        s.detail.code
    })
}

/// Size the argument list to `count` zeroed values; return its address, or 0 above 16777216.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_args(count: u32) -> u32 {
    with_state(0, |s| match usize::try_from(count) {
        Ok(n) if n <= MAX_LIST => {
            s.args.clear();
            s.args.resize(n, 0.0);
            address(s.args.as_ptr())
        }
        _ => 0,
    })
}
/// Call a function with the f64 arguments; return the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Call a function with each float argument rounded to f32; return the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_result_ptr() -> u32 {
    with_state(0, |s| address(s.out.as_ptr()))
}
/// Count of values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_result_len() -> u32 {
    with_state(0, |s| u32::try_from(s.out.len()).unwrap_or(0))
}
/// Address of the error detail record of the C library, set by the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_error_ptr() -> u32 {
    with_state(0, |s| address(&raw const s.detail))
}
/// Count of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the NUL-terminated name of a function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |n| address(n.as_ptr()))
}
/// Address of the NUL-terminated name of a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_status_name(status: i32) -> u32 {
    let name = match status {
        0 => c"ok",
        RM_EXPMATH_WASM_BAD_CALL => c"bad_call",
        s if s & 255 == 1 => c"invalid_input",
        s if s & 255 == 2 => c"no_value",
        _ => c"unknown",
    };
    address(name.as_ptr())
}
/// Address of the NUL-terminated version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_wasm_version() -> u32 {
    address(concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(i: i64) -> f64 {
        f64::from_bits(u64::from_ne_bytes(i.to_ne_bytes()))
    }
    fn bi(v: &[i64]) -> Vec<f64> {
        v.iter().map(|i| b(*i)).collect()
    }
    fn got<T: Float>(f: u32, args: &[f64]) -> Option<Vec<f64>> {
        let mut out = Vec::new();
        call::<T>(f, args, &mut out).ok().map(|()| out)
    }
    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }
    fn same<T: Float>(f: u32, args: &[f64], expected: &[f64]) {
        let g = got::<T>(f, args);
        assert_eq!(g.as_deref().map(bits), Some(bits(expected)), "function {f}");
    }

    #[test]
    fn contfrac_lll_pade_give_core_bits() {
        let x = 3.245_f64;
        let mut t = [0_i64; 6];
        let (k, c) = contfrac::cf_terms(x, &mut t).ok().unwrap_or_default();
        let mut e = vec![num(k), f64::from(u8::from(c))];
        pi(&mut e, &t);
        same::<f64>(0, &[x, 6.0], &e);
        let (mut p, mut q) = ([0_i64; 3], [0_i64; 3]);
        assert!(contfrac::convergents(&[1, 2, 3], &mut p, &mut q).is_ok());
        let mut e = Vec::new();
        pi(&mut e, &p);
        pi(&mut e, &q);
        same::<f64>(1, &bi(&[1, 2, 3]), &e);
        let v = contfrac::cf_value::<f32>(&[3, 7, 15])
            .ok()
            .unwrap_or_default();
        same::<f32>(2, &bi(&[3, 7, 15]), &[f64::from(v)]);
        let mut m = [1_i64, 0, 5, 1];
        let s = lll::lll_reduce(&mut m, 2).ok().unwrap_or_default();
        let mut e = vec![f64::from(s)];
        pi(&mut e, &m);
        let mut a = vec![2.0];
        a.extend(bi(&[1, 0, 5, 1]));
        same::<f64>(3, &a, &e);
        let c = [1.0_f64, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0];
        let (mut n, mut d, mut w) = ([0.0_f64; 3], [0.0_f64; 3], [0.0_f64; 12]);
        assert!(pade(&c, &mut n, &mut d, &mut w).is_ok());
        let mut a = vec![3.0, 3.0, 12.0];
        a.extend(c);
        same::<f64>(8, &a, &[n, d].concat());
        let mut o = [0.0_f32; 5];
        assert!(pade::series_exp(&floats::<f32>(&c), &mut o).is_ok());
        same::<f32>(11, &c, &o.map(f64::from));
    }

    #[test]
    fn identify_quadratic_rational_give_core_bits() {
        let (x, w) = (2.0_f64.sqrt(), [1.0, 2.0_f64.sqrt(), 2.0]);
        let mut c = [0_i64; 3];
        assert!(identify::find_poly(x, 100, 200, &mut c).is_ok());
        let a = vec![x, b(100), 200.0, 3.0];
        let mut e = Vec::new();
        pi(&mut e, &c);
        same::<f64>(14, &a, &e);
        let mut r = [0_i64; 3];
        let it = pslq(&w, 100, 200, &mut r).ok().unwrap_or_default();
        let mut e = vec![f64::from(it)];
        pi(&mut e, &r);
        same::<f64>(13, &[b(100), 200.0, w[0], w[1], w[2]], &e);
        let (p, q) = quadratic::pell(61).ok().unwrap_or_default();
        same::<f64>(
            17,
            &[f64::from_bits(61)],
            &[f64::from_bits(p), f64::from_bits(q)],
        );
        let (p, q) = rational::best_rational(0.333_f32, 100)
            .ok()
            .unwrap_or_default();
        same::<f32>(25, &[0.333, 100.0], &[b(p), f64::from(q)]);
        let (p, q) = rational::rational_within(0.333_f64, 0.01)
            .ok()
            .unwrap_or_default();
        same::<f64>(26, &[0.333, 0.01], &[b(p), f64::from(q)]);
    }

    #[test]
    fn errors_give_c_codes_and_details() {
        let mut out = vec![1.0];
        assert!(matches!(
            call::<f64>(0, &[1.0], &mut out),
            Err(Fault::BadCall(_))
        ));
        assert_eq!(out.len(), 0);
        assert!(matches!(
            call::<f64>(99, &[], &mut out),
            Err(Fault::BadCall(_))
        ));
        assert!(matches!(
            call::<f64>(17, &[f64::from_bits(0)], &mut out),
            Err(Fault::Core(_))
        ));
        // Addresses are 0 on a 64-bit host, so the exports are checked through the state.
        let _ = rm_expmath_wasm_args(1);
        assert_eq!(rm_expmath_wasm_call(0), RM_EXPMATH_WASM_BAD_CALL);
        assert_eq!(rm_expmath_wasm_result_len(), 0);
        assert_eq!(rm_expmath_wasm_call(99), RM_EXPMATH_WASM_BAD_CALL);
        let _ = rm_expmath_wasm_args(2);
        with_state((), |s| s.args.copy_from_slice(&[1.0, -1.0]));
        let status = rm_expmath_wasm_call(26);
        let params = PARAMS.get(26).copied().unwrap_or(&[]);
        let e = rational::rational_within(1.0_f64, -1.0).err();
        let fault = e.map(|e| fault_of(&e, params).detail());
        assert_eq!(fault.map(|d| d.code), Some(status));
        assert!(status > 256);
        let detail = with_state(None, |s| Some(s.detail));
        assert_eq!(detail.map(|d| d.code), Some(status));
        assert_eq!(detail.map(|d| d.field[0]), fault.map(|d| d.field[0]));
    }

    #[test]
    fn names_match_function_count() {
        assert_eq!(FUNCTION_NAMES.len(), 27);
        assert_eq!(PARAMS.len(), FUNCTION_NAMES.len());
        assert_eq!(rm_expmath_wasm_function_count(), 27);
        assert_eq!(rm_expmath_wasm_function_name(27), 0);
    }
}
