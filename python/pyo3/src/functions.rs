//! The public functions of the ctypes package `pyrmathexpmath`, grouped by the source module of the
//! crate. Each function has the name, the parameter names and the results of its ctypes form.
//! Slices come in through the buffer protocol (or any sequence) and output slices are written
//! back in place, also when the call fails, as the ctypes layer does. Pure math runs with the
//! GIL released (`Python::detach`).

use pyo3::IntoPyObjectExt;
use pyo3::buffer::{Element, PyBuffer};
use pyo3::prelude::*;
use ricemath_expmath as ex;
use ricemath_expmath::Error;

use crate::rust_error;

/// One item of a slice: read from a buffer of the same type, or from any sequence item.
trait Item: Element + Copy + Send + 'static {
    /// Convert one Python object as the ctypes layer converts it.
    fn get(obj: &Bound<'_, PyAny>) -> PyResult<Self>;
}

/// A float type of the crate: `f64` or `f32`.
trait Num: Item + ex::Float {
    /// The Python float value (exact for both types).
    fn out(self) -> f64;
}

/// Implement [`Item`] with `extract`.
macro_rules! item {
    ($($t:ty),*) => {$(
        impl Item for $t {
            fn get(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
                obj.extract::<$t>()
            }
        }
    )*};
}
item!(i64, u64, f64, f32);

impl Num for f64 {
    fn out(self) -> f64 {
        self
    }
}

impl Num for f32 {
    fn out(self) -> f64 {
        f64::from(self)
    }
}

/// Read a slice through the buffer protocol when the item type matches, else item by item.
fn read<T: Item>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(obj) {
        return buffer.to_vec(obj.py());
    }
    obj.try_iter()?.map(|item| T::get(&item?)).collect()
}

/// Write an output slice back into the caller's object, item by item.
fn put<V: for<'py> IntoPyObject<'py> + Copy>(obj: &Bound<'_, PyAny>, values: &[V]) -> PyResult<()> {
    for (index, value) in values.iter().enumerate() {
        obj.set_item(index, *value)?;
    }
    Ok(())
}

/// Write a float output slice back as Python floats.
fn put_num<T: Num>(obj: &Bound<'_, PyAny>, values: &[T]) -> PyResult<()> {
    put(obj, &values.iter().map(|v| v.out()).collect::<Vec<f64>>())
}

/// The exception of a Rust error; `params` are the C parameter names, separated by spaces.
fn fail<'a>(module: &'a Bound<'_, PyModule>, params: &'a str) -> impl Fn(Error) -> PyErr + 'a {
    move |error| rust_error(module, &error, &params.split(' ').collect::<Vec<_>>())
}

/// Two Python functions (f64 and f32) over one generic body.
macro_rules! float_pair {
    ($f64:ident, $f32:ident, $body:ident, $($arg:ident),+) => {
        #[doc = concat!("The f64 form of `", stringify!($f64), "` of the ctypes package.")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($arg),+))]
        fn $f64(module: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
            $body::<f64>(module, $($arg),+)
        }
        #[doc = concat!("The f32 form of `", stringify!($f64), "` of the ctypes package.")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($arg),+))]
        fn $f32(module: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
            $body::<f32>(module, $($arg),+)
        }
    };
}

/// Two Python functions over one integer body: the `_f32` name is an alias, as in ctypes.
macro_rules! int_pair {
    ($f64:ident, $f32:ident, $body:ident, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($f64), "` of the ctypes package.")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($arg),+))]
        fn $f64(module: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
            $body(module, $($arg),+)
        }
        #[doc = concat!("`", stringify!($f32), "`: the same integer function as `", stringify!($f64), "`.")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($arg),+))]
        fn $f32(module: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
            $body(module, $($arg),+)
        }
    };
}

/// Shorthand for the module and argument types of a body.
type M<'a, 'py> = &'a Bound<'py, PyModule>;
/// Shorthand for one argument.
type A<'a, 'py> = &'a Bound<'py, PyAny>;
/// The result of each function.
type R = PyResult<Py<PyAny>>;

// ---- source module contfrac ----

fn cf_terms_body<T: Num>(m: M<'_, '_>, x: A<'_, '_>, terms: A<'_, '_>) -> R {
    let xv = T::get(x)?;
    let mut buf = read::<i64>(terms)?;
    let (r, buf) = m
        .py()
        .detach(move || (ex::contfrac::cf_terms(xv, &mut buf), buf));
    put(terms, &buf)?;
    let (n, complete) = r.map_err(fail(m, "x terms terms_len out_n out_complete"))?;
    (n, complete).into_py_any(m.py())
}
float_pair!(cf_terms, cf_terms_f32, cf_terms_body, x, terms);

fn convergents_body(m: M<'_, '_>, terms: A<'_, '_>, p: A<'_, '_>, q: A<'_, '_>) -> R {
    let t = read::<i64>(terms)?;
    let mut pv = read::<i64>(p)?;
    let mut qv = read::<i64>(q)?;
    let (r, pv, qv) = m
        .py()
        .detach(move || (ex::contfrac::convergents(&t, &mut pv, &mut qv), pv, qv));
    put(p, &pv)?;
    put(q, &qv)?;
    r.map_err(fail(m, "terms terms_len p p_len q q_len"))?;
    Ok(m.py().None())
}
int_pair!(convergents, convergents_f32, convergents_body, terms, p, q);

fn cf_value_body<T: Num>(m: M<'_, '_>, terms: A<'_, '_>) -> R {
    let t = read::<i64>(terms)?;
    let r = m.py().detach(move || ex::contfrac::cf_value::<T>(&t));
    r.map_err(fail(m, "terms terms_len out"))?
        .out()
        .into_py_any(m.py())
}
float_pair!(cf_value, cf_value_f32, cf_value_body, terms);

// ---- source module rational ----

fn best_rational_body<T: Num>(m: M<'_, '_>, x: A<'_, '_>, max_den: A<'_, '_>) -> R {
    let xv = T::get(x)?;
    let d = max_den.extract::<u32>()?;
    let r = m.py().detach(move || ex::rational::best_rational(xv, d));
    r.map_err(fail(m, "x max_den out_p out_q"))?
        .into_py_any(m.py())
}
float_pair!(
    best_rational,
    best_rational_f32,
    best_rational_body,
    x,
    max_den
);

fn rational_within_body<T: Num>(m: M<'_, '_>, x: A<'_, '_>, tol: A<'_, '_>) -> R {
    let xv = T::get(x)?;
    let tv = T::get(tol)?;
    let r = m.py().detach(move || ex::rational::rational_within(xv, tv));
    r.map_err(fail(m, "x tol out_p out_q"))?.into_py_any(m.py())
}
float_pair!(
    rational_within,
    rational_within_f32,
    rational_within_body,
    x,
    tol
);

fn farey_neighbors_body(m: M<'_, '_>, p: A<'_, '_>, q: A<'_, '_>, n: A<'_, '_>) -> R {
    let (pv, qv, nv) = (
        p.extract::<i64>()?,
        q.extract::<u32>()?,
        n.extract::<u32>()?,
    );
    let r = m
        .py()
        .detach(move || ex::rational::farey_neighbors(pv, qv, nv));
    let (left, right) = r.map_err(fail(m, "p q n left_num left_den right_num right_den"))?;
    (left, right).into_py_any(m.py())
}
int_pair!(
    farey_neighbors,
    farey_neighbors_f32,
    farey_neighbors_body,
    p,
    q,
    n
);

fn simplest_between_body(
    m: M<'_, '_>,
    p1: A<'_, '_>,
    q1: A<'_, '_>,
    p2: A<'_, '_>,
    q2: A<'_, '_>,
) -> R {
    let (a, b) = (p1.extract::<i64>()?, q1.extract::<u32>()?);
    let (c, d) = (p2.extract::<i64>()?, q2.extract::<u32>()?);
    let r = m
        .py()
        .detach(move || ex::rational::simplest_between(a, b, c, d));
    r.map_err(fail(m, "p1 q1 p2 q2 out_p out_q"))?
        .into_py_any(m.py())
}
int_pair!(
    simplest_between,
    simplest_between_f32,
    simplest_between_body,
    p1,
    q1,
    p2,
    q2
);

// ---- source module quadratic ----

fn sqrt_cf_body(m: M<'_, '_>, n: A<'_, '_>, terms: A<'_, '_>) -> R {
    let nv = n.extract::<u64>()?;
    let mut buf = read::<u64>(terms)?;
    let (r, buf) = m
        .py()
        .detach(move || (ex::quadratic::sqrt_cf(nv, &mut buf), buf));
    put(terms, &buf)?;
    r.into_py_any(m.py())
}
int_pair!(sqrt_cf, sqrt_cf_f32, sqrt_cf_body, n, terms);

fn pell_body(m: M<'_, '_>, n: A<'_, '_>) -> R {
    let nv = n.extract::<u64>()?;
    let r = m.py().detach(move || ex::quadratic::pell(nv));
    r.map_err(fail(m, "n out_x out_y"))?.into_py_any(m.py())
}
int_pair!(pell, pell_f32, pell_body, n);

fn quadratic_cf_body(
    m: M<'_, '_>,
    p: A<'_, '_>,
    q: A<'_, '_>,
    d: A<'_, '_>,
    terms: A<'_, '_>,
) -> R {
    let (pv, qv, dv) = (
        p.extract::<i64>()?,
        q.extract::<i64>()?,
        d.extract::<u64>()?,
    );
    let mut buf = read::<i64>(terms)?;
    let (r, buf) = m
        .py()
        .detach(move || (ex::quadratic::quadratic_cf(pv, qv, dv, &mut buf), buf));
    put(terms, &buf)?;
    r.map_err(fail(m, "p q d terms terms_len out_k out_period"))?
        .into_py_any(m.py())
}
int_pair!(
    quadratic_cf,
    quadratic_cf_f32,
    quadratic_cf_body,
    p,
    q,
    d,
    terms
);

fn pell_negative_body(m: M<'_, '_>, n: A<'_, '_>) -> R {
    let nv = n.extract::<u64>()?;
    let r = m.py().detach(move || ex::quadratic::pell_negative(nv));
    r.map_err(fail(m, "n out_x out_y"))?.into_py_any(m.py())
}
int_pair!(pell_negative, pell_negative_f32, pell_negative_body, n);

fn pell_nth_body(m: M<'_, '_>, n: A<'_, '_>, k: A<'_, '_>) -> R {
    let (nv, kv) = (n.extract::<u64>()?, k.extract::<u32>()?);
    let r = m.py().detach(move || ex::quadratic::pell_nth(nv, kv));
    r.map_err(fail(m, "n k out_x out_y"))?.into_py_any(m.py())
}
int_pair!(pell_nth, pell_nth_f32, pell_nth_body, n, k);

fn pell_general_body(m: M<'_, '_>, n: A<'_, '_>, c: A<'_, '_>, out: A<'_, '_>) -> R {
    let (nv, cv) = (n.extract::<u64>()?, c.extract::<i64>()?);
    let mut pairs = Vec::new();
    for item in out.try_iter()? {
        let item = item?;
        pairs.push((
            item.get_item(0)?.extract::<u64>()?,
            item.get_item(1)?.extract::<u64>()?,
        ));
    }
    let (r, pairs) = m.py().detach(move || {
        let mut all = [(0_u64, 0_u64); 128];
        let r = ex::quadratic::pell_general(nv, cv, &mut all);
        if let Ok(count) = r {
            for (slot, pair) in pairs.iter_mut().zip(all).take(count) {
                *slot = pair;
            }
        }
        (r, pairs)
    });
    put(out, &pairs)?;
    r.map_err(fail(m, "n c out out_len out_count"))?
        .into_py_any(m.py())
}
int_pair!(pell_general, pell_general_f32, pell_general_body, n, c, out);

fn pell_general_next_body(m: M<'_, '_>, n: A<'_, '_>, x: A<'_, '_>, y: A<'_, '_>) -> R {
    let (nv, xv, yv) = (
        n.extract::<u64>()?,
        x.extract::<u64>()?,
        y.extract::<u64>()?,
    );
    let r = m
        .py()
        .detach(move || ex::quadratic::pell_general_next(nv, xv, yv));
    r.map_err(fail(m, "n x y out_x out_y"))?.into_py_any(m.py())
}
int_pair!(
    pell_general_next,
    pell_general_next_f32,
    pell_general_next_body,
    n,
    x,
    y
);

// ---- source module pade ----

fn pade_body<T: Num>(
    m: M<'_, '_>,
    c: A<'_, '_>,
    num: A<'_, '_>,
    den: A<'_, '_>,
    work: A<'_, '_>,
) -> R {
    let cv = read::<T>(c)?;
    let mut nv = read::<T>(num)?;
    let mut dv = read::<T>(den)?;
    let mut wv = read::<T>(work)?;
    let (r, nv, dv, wv) = m.py().detach(move || {
        let r = ex::pade::pade(&cv, &mut nv, &mut dv, &mut wv);
        (r, nv, dv, wv)
    });
    put_num(num, &nv)?;
    put_num(den, &dv)?;
    put_num(work, &wv)?;
    r.map_err(fail(m, "c c_len num num_len den den_len work work_len"))?;
    Ok(m.py().None())
}
float_pair!(pade, pade_f32, pade_body, c, num, den, work);

fn pade_eval_body<T: Num>(m: M<'_, '_>, num: A<'_, '_>, den: A<'_, '_>, x: A<'_, '_>) -> R {
    let nv = read::<T>(num)?;
    let dv = read::<T>(den)?;
    let xv = T::get(x)?;
    let r = m.py().detach(move || ex::pade::pade_eval(&nv, &dv, xv));
    r.map_err(fail(m, "num num_len den den_len x out"))?
        .out()
        .into_py_any(m.py())
}
float_pair!(pade_eval, pade_eval_f32, pade_eval_body, num, den, x);

/// The signature of the three series functions of the crate.
type Series<T> = fn(&[T], &mut [T]) -> Result<(), Error>;

/// The common body of the three series functions.
fn series<T: Num>(m: M<'_, '_>, f: A<'_, '_>, out: A<'_, '_>, run: Series<T>) -> R {
    let fv = read::<T>(f)?;
    let mut ov = read::<T>(out)?;
    let (r, ov) = m.py().detach(move || (run(&fv, &mut ov), ov));
    put_num(out, &ov)?;
    r.map_err(fail(m, "f f_len out out_len"))?;
    Ok(m.py().None())
}

fn series_reciprocal_body<T: Num>(m: M<'_, '_>, f: A<'_, '_>, out: A<'_, '_>) -> R {
    series(m, f, out, ex::pade::series_reciprocal::<T>)
}
float_pair!(
    series_reciprocal,
    series_reciprocal_f32,
    series_reciprocal_body,
    f,
    out
);

fn series_exp_body<T: Num>(m: M<'_, '_>, f: A<'_, '_>, out: A<'_, '_>) -> R {
    series(m, f, out, ex::pade::series_exp::<T>)
}
float_pair!(series_exp, series_exp_f32, series_exp_body, f, out);

fn series_log_body<T: Num>(m: M<'_, '_>, f: A<'_, '_>, out: A<'_, '_>) -> R {
    series(m, f, out, ex::pade::series_log::<T>)
}
float_pair!(series_log, series_log_f32, series_log_body, f, out);

// ---- source module pslq ----

fn pslq_body<T: Num>(
    m: M<'_, '_>,
    x: A<'_, '_>,
    max_coeff: A<'_, '_>,
    max_iter: A<'_, '_>,
    rel: A<'_, '_>,
) -> R {
    let xv = read::<T>(x)?;
    let (mc, mi) = (max_coeff.extract::<i64>()?, max_iter.extract::<u32>()?);
    let mut rv = read::<i64>(rel)?;
    let (r, rv) = m
        .py()
        .detach(move || (ex::pslq::pslq(&xv, mc, mi, &mut rv), rv));
    put(rel, &rv)?;
    r.map_err(fail(m, "x x_len max_coeff max_iter rel rel_len out"))?
        .into_py_any(m.py())
}
float_pair!(pslq, pslq_f32, pslq_body, x, max_coeff, max_iter, rel);

// ---- source module lll ----

fn lll_reduce_body(m: M<'_, '_>, basis: A<'_, '_>, dim: A<'_, '_>) -> R {
    let mut bv = read::<i64>(basis)?;
    let d = dim.extract::<usize>()?;
    let (r, bv) = m.py().detach(move || (ex::lll::lll_reduce(&mut bv, d), bv));
    put(basis, &bv)?;
    r.map_err(fail(m, "basis basis_len dim out"))?
        .into_py_any(m.py())
}
int_pair!(lll_reduce, lll_reduce_f32, lll_reduce_body, basis, dim);

fn hermite_normal_form_body(m: M<'_, '_>, a: A<'_, '_>, cols: A<'_, '_>) -> R {
    let mut av = read::<i64>(a)?;
    let c = cols.extract::<usize>()?;
    let (r, av) = m
        .py()
        .detach(move || (ex::lll::hermite_normal_form(&mut av, c), av));
    put(a, &av)?;
    r.map_err(fail(m, "a a_len cols out"))?.into_py_any(m.py())
}
int_pair!(
    hermite_normal_form,
    hermite_normal_form_f32,
    hermite_normal_form_body,
    a,
    cols
);

fn smith_normal_form_body(m: M<'_, '_>, a: A<'_, '_>, cols: A<'_, '_>, diag: A<'_, '_>) -> R {
    let mut av = read::<i64>(a)?;
    let c = cols.extract::<usize>()?;
    let mut dv = read::<i64>(diag)?;
    let (r, av, dv) = m.py().detach(move || {
        let r = ex::lll::smith_normal_form(&mut av, c, &mut dv);
        (r, av, dv)
    });
    put(a, &av)?;
    put(diag, &dv)?;
    r.map_err(fail(m, "a a_len cols diag diag_len out"))?
        .into_py_any(m.py())
}
int_pair!(
    smith_normal_form,
    smith_normal_form_f32,
    smith_normal_form_body,
    a,
    cols,
    diag
);

fn integer_kernel_body(m: M<'_, '_>, a: A<'_, '_>, cols: A<'_, '_>, kernel: A<'_, '_>) -> R {
    let av = read::<i64>(a)?;
    let c = cols.extract::<usize>()?;
    let mut kv = read::<i64>(kernel)?;
    let (r, kv) = m
        .py()
        .detach(move || (ex::lll::integer_kernel(&av, c, &mut kv), kv));
    put(kernel, &kv)?;
    r.map_err(fail(m, "a a_len cols kernel kernel_len out"))?
        .into_py_any(m.py())
}
int_pair!(
    integer_kernel,
    integer_kernel_f32,
    integer_kernel_body,
    a,
    cols,
    kernel
);

fn solve_integer_body(
    m: M<'_, '_>,
    a: A<'_, '_>,
    cols: A<'_, '_>,
    b: A<'_, '_>,
    x: A<'_, '_>,
) -> R {
    let av = read::<i64>(a)?;
    let c = cols.extract::<usize>()?;
    let bv = read::<i64>(b)?;
    let mut xv = read::<i64>(x)?;
    let (r, xv) = m
        .py()
        .detach(move || (ex::lll::solve_integer(&av, c, &bv, &mut xv), xv));
    put(x, &xv)?;
    r.map_err(fail(m, "a a_len cols b b_len x x_len"))?;
    Ok(m.py().None())
}
int_pair!(
    solve_integer,
    solve_integer_f32,
    solve_integer_body,
    a,
    cols,
    b,
    x
);

// ---- source module identify ----

fn find_poly_body<T: Num>(
    m: M<'_, '_>,
    x: A<'_, '_>,
    max_coeff: A<'_, '_>,
    max_iter: A<'_, '_>,
    coeffs: A<'_, '_>,
) -> R {
    let xv = T::get(x)?;
    let (mc, mi) = (max_coeff.extract::<i64>()?, max_iter.extract::<u32>()?);
    let mut cv = read::<i64>(coeffs)?;
    let (r, cv) = m
        .py()
        .detach(move || (ex::identify::find_poly(xv, mc, mi, &mut cv), cv));
    put(coeffs, &cv)?;
    r.map_err(fail(m, "x max_coeff max_iter coeffs coeffs_len"))?;
    Ok(m.py().None())
}
float_pair!(
    find_poly,
    find_poly_f32,
    find_poly_body,
    x,
    max_coeff,
    max_iter,
    coeffs
);

fn identify_linear_body<T: Num>(
    m: M<'_, '_>,
    x: A<'_, '_>,
    basis: A<'_, '_>,
    max_coeff: A<'_, '_>,
    max_iter: A<'_, '_>,
    coeffs: A<'_, '_>,
) -> R {
    let xv = T::get(x)?;
    let bv = read::<T>(basis)?;
    let (mc, mi) = (max_coeff.extract::<i64>()?, max_iter.extract::<u32>()?);
    let mut cv = read::<i64>(coeffs)?;
    let (r, cv) = m.py().detach(move || {
        let r = ex::identify::identify_linear(xv, &bv, mc, mi, &mut cv);
        (r, cv)
    });
    put(coeffs, &cv)?;
    r.map_err(fail(
        m,
        "x basis basis_len max_coeff max_iter coeffs coeffs_len",
    ))?;
    Ok(m.py().None())
}
float_pair!(
    identify_linear,
    identify_linear_f32,
    identify_linear_body,
    x,
    basis,
    max_coeff,
    max_iter,
    coeffs
);

/// Add each function to the module.
macro_rules! add {
    ($module:ident, $($name:ident),+) => {
        $($module.add_function(wrap_pyfunction!($name, $module)?)?;)+
    };
}

/// Add every public function of the ctypes package to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(
        module,
        cf_terms,
        cf_terms_f32,
        convergents,
        convergents_f32,
        cf_value,
        cf_value_f32
    );
    add!(
        module,
        best_rational,
        best_rational_f32,
        rational_within,
        rational_within_f32
    );
    add!(
        module,
        farey_neighbors,
        farey_neighbors_f32,
        simplest_between,
        simplest_between_f32
    );
    add!(
        module,
        sqrt_cf,
        sqrt_cf_f32,
        pell,
        pell_f32,
        quadratic_cf,
        quadratic_cf_f32
    );
    add!(
        module,
        pell_negative,
        pell_negative_f32,
        pell_nth,
        pell_nth_f32
    );
    add!(
        module,
        pell_general,
        pell_general_f32,
        pell_general_next,
        pell_general_next_f32
    );
    add!(module, pade, pade_f32, pade_eval, pade_eval_f32);
    add!(
        module,
        series_reciprocal,
        series_reciprocal_f32,
        series_exp,
        series_exp_f32
    );
    add!(module, series_log, series_log_f32, pslq, pslq_f32);
    add!(
        module,
        lll_reduce,
        lll_reduce_f32,
        hermite_normal_form,
        hermite_normal_form_f32
    );
    add!(
        module,
        smith_normal_form,
        smith_normal_form_f32,
        integer_kernel,
        integer_kernel_f32
    );
    add!(
        module,
        solve_integer,
        solve_integer_f32,
        find_poly,
        find_poly_f32
    );
    add!(module, identify_linear, identify_linear_f32);
    Ok(())
}
