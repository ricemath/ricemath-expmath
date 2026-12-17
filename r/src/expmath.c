/* .Call wrappers over the C library of capi/ (header capi/include/ricemath_expmath.h).
 * Every wrapper takes plain R numeric vectors and returns a list with status, kind, field,
 * reason and value. The R code turns a non-zero status into an R error. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <string.h>
#include "ricemath_expmath.h"

#define MAXEXACT 9007199254740992.0
#define MAXALLOC 100000000.0

typedef rm_expmath_error_detail detail_t;

static SEXP wrap(int32_t status, const detail_t *d, SEXP value)
{
    static const char *const names[] = {"status", "kind", "field", "reason", "value"};
    SEXP out, nm;
    PROTECT(value);
    out = PROTECT(allocVector(VECSXP, 5));
    nm = PROTECT(allocVector(STRSXP, 5));
    for (int i = 0; i < 5; i++) {
        SET_STRING_ELT(nm, i, mkChar(names[i]));
    }
    setAttrib(out, R_NamesSymbol, nm);
    SET_VECTOR_ELT(out, 0, ScalarInteger((int)status));
    SET_VECTOR_ELT(out, 1, mkString(status == 0 ? "" : rm_expmath_error_kind_name(status)));
    SET_VECTOR_ELT(out, 2, mkString(status == 0 ? "" : d->field));
    SET_VECTOR_ELT(out, 3, mkString(status == 0 ? "" : d->reason));
    SET_VECTOR_ELT(out, 4, status == 0 ? value : R_NilValue);
    UNPROTECT(3);
    return out;
}

static SEXP bad(const char *field, const char *reason)
{
    detail_t d;
    memset(&d, 0, sizeof d);
    d.code = RM_EXPMATH_INVALID_INPUT;
    strncpy(d.field, field, sizeof d.field - 1);
    strncpy(d.reason, reason, sizeof d.reason - 1);
    return wrap(RM_EXPMATH_INVALID_INPUT, &d, R_NilValue);
}

static SEXP numvec(const double *v, size_t n)
{
    SEXP s = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    if (n > 0) {
        memcpy(REAL(s), v, n * sizeof(double));
    }
    UNPROTECT(1);
    return s;
}

static double *dbuf(size_t n) { return (double *)R_alloc(n ? n : 1, sizeof(double)); }
static int64_t *ibuf(size_t n) { return (int64_t *)R_alloc(n ? n : 1, sizeof(int64_t)); }
static uint64_t *ubuf(size_t n) { return (uint64_t *)R_alloc(n ? n : 1, sizeof(uint64_t)); }

/* Input conversion. Each returns 1 on success and 0 when the value does not fit the C type. */
static int scalar(SEXP x, double *v)
{
    if (TYPEOF(x) != REALSXP || XLENGTH(x) != 1) { return 0; }
    *v = REAL(x)[0];
    return 1;
}

static int whole(double v, double lo, double hi)
{
    return isfinite(v) && v == floor(v) && v >= lo && v <= hi;
}

static int get_i64(SEXP x, int64_t *v)
{
    double d;
    if (!scalar(x, &d) || !whole(d, -MAXEXACT, MAXEXACT)) { return 0; }
    *v = (int64_t)d;
    return 1;
}

static int get_u64(SEXP x, uint64_t *v)
{
    double d;
    if (!scalar(x, &d) || !whole(d, 0.0, MAXEXACT)) { return 0; }
    *v = (uint64_t)d;
    return 1;
}

static int get_u32(SEXP x, uint32_t *v)
{
    double d;
    if (!scalar(x, &d) || !whole(d, 0.0, 4294967295.0)) { return 0; }
    *v = (uint32_t)d;
    return 1;
}

static int get_size(SEXP x, size_t *v)
{
    double d;
    if (!scalar(x, &d) || !whole(d, 0.0, MAXALLOC)) { return 0; }
    *v = (size_t)d;
    return 1;
}

static int get_dbl(SEXP x, double *v) { return scalar(x, v); }

static int get_dvec(SEXP x, const double **v, size_t *n)
{
    if (TYPEOF(x) != REALSXP) { return 0; }
    *v = REAL(x);
    *n = (size_t)XLENGTH(x);
    return 1;
}

static int get_ivec(SEXP x, int64_t **v, size_t *n)
{
    if (TYPEOF(x) != REALSXP) { return 0; }
    *n = (size_t)XLENGTH(x);
    *v = ibuf(*n);
    for (size_t i = 0; i < *n; i++) {
        double d = REAL(x)[i];
        if (!whole(d, -MAXEXACT, MAXEXACT)) { return 0; }
        (*v)[i] = (int64_t)d;
    }
    return 1;
}

static void from_i(const int64_t *a, size_t n, double *o) { for (size_t i = 0; i < n; i++) { o[i] = (double)a[i]; } }
static void from_u(const uint64_t *a, size_t n, double *o) { for (size_t i = 0; i < n; i++) { o[i] = (double)a[i]; } }

#define NEED(ok, name) if (!(ok)) { return bad(name, "not a value of the expected type"); }
#define DONE(st, d, val) return wrap((st), &(d), (st) == 0 ? (val) : R_NilValue)
#define FAIL_IF(st, d) if ((st) != 0) { return wrap((st), &(d), R_NilValue); }

SEXP rm_r_version(void) { return mkString(rm_expmath_version()); }

SEXP rm_r_constant(SEXP c)
{
    detail_t d; double v = 0.0; int64_t ci;
    NEED(get_i64(c, &ci) && ci >= -2147483647 && ci <= 2147483647, "c");
    int32_t st = rm_expmath_constant((int32_t)ci, &v, &d);
    DONE(st, d, numvec(&v, 1));
}

SEXP rm_r_constant_dd(SEXP c)
{
    detail_t d; double v[2] = {0.0, 0.0}; int64_t ci;
    NEED(get_i64(c, &ci) && ci >= -2147483647 && ci <= 2147483647, "c");
    int32_t st = rm_expmath_constant_dd((int32_t)ci, &v[0], &v[1], &d);
    DONE(st, d, numvec(v, 2));
}

SEXP rm_r_cf_terms(SEXP x, SEXP len)
{
    detail_t d; double xv; size_t n; size_t got = 0; int32_t complete = 0;
    NEED(get_dbl(x, &xv), "x"); NEED(get_size(len, &n), "terms");
    int64_t *t = ibuf(n);
    int32_t st = rm_expmath_cf_terms(xv, t, n, &got, &complete, &d);
    FAIL_IF(st, d);
    double *o = dbuf(got + 2);
    o[0] = (double)got; o[1] = (double)complete;
    from_i(t, got, o + 2);
    return wrap(0, &d, numvec(o, got + 2));
}

SEXP rm_r_convergents(SEXP terms, SEXP plen, SEXP qlen)
{
    detail_t d; int64_t *t; size_t nt, np, nq;
    NEED(get_ivec(terms, &t, &nt), "terms"); NEED(get_size(plen, &np), "p"); NEED(get_size(qlen, &nq), "q");
    int64_t *p = ibuf(np), *q = ibuf(nq);
    int32_t st = rm_expmath_convergents(t, nt, p, np, q, nq, &d);
    FAIL_IF(st, d);
    double *o = dbuf(np + nq);
    from_i(p, np, o); from_i(q, nq, o + np);
    return wrap(0, &d, numvec(o, np + nq));
}

SEXP rm_r_cf_value(SEXP terms)
{
    detail_t d; int64_t *t; size_t nt; double v = 0.0;
    NEED(get_ivec(terms, &t, &nt), "terms");
    int32_t st = rm_expmath_cf_value(t, nt, &v, &d);
    DONE(st, d, numvec(&v, 1));
}

SEXP rm_r_best_rational(SEXP x, SEXP maxden)
{
    detail_t d; double xv; uint32_t md; int64_t p = 0; uint32_t q = 0;
    NEED(get_dbl(x, &xv), "x"); NEED(get_u32(maxden, &md), "max_den");
    int32_t st = rm_expmath_best_rational(xv, md, &p, &q, &d);
    double o[2] = {(double)p, (double)q};
    DONE(st, d, numvec(o, 2));
}

SEXP rm_r_rational_within(SEXP x, SEXP tol)
{
    detail_t d; double xv, tv; int64_t p = 0; uint32_t q = 0;
    NEED(get_dbl(x, &xv), "x"); NEED(get_dbl(tol, &tv), "tol");
    int32_t st = rm_expmath_rational_within(xv, tv, &p, &q, &d);
    double o[2] = {(double)p, (double)q};
    DONE(st, d, numvec(o, 2));
}

SEXP rm_r_sqrt_cf(SEXP n, SEXP len)
{
    detail_t d; uint64_t nv; size_t nt; uint64_t a0 = 0; size_t period = 0;
    NEED(get_u64(n, &nv), "n"); NEED(get_size(len, &nt), "terms");
    uint64_t *t = ubuf(nt);
    int32_t st = rm_expmath_sqrt_cf(nv, t, nt, &a0, &period, &d);
    FAIL_IF(st, d);
    size_t k = period < nt ? period : nt;
    double *o = dbuf(k + 2);
    o[0] = (double)a0; o[1] = (double)period;
    from_u(t, k, o + 2);
    return wrap(0, &d, numvec(o, k + 2));
}

/* Two unsigned results from one call with one to three unsigned arguments. */
static SEXP pell_like(int which, SEXP a, SEXP b, SEXP c)
{
    detail_t d; uint64_t n, x = 0, y = 0, ox = 0, oy = 0; uint32_t k = 0; int32_t st = 0;
    NEED(get_u64(a, &n), "n");
    if (which == 0) {
        st = rm_expmath_pell(n, &ox, &oy, &d);
    } else if (which == 1) {
        st = rm_expmath_pell_negative(n, &ox, &oy, &d);
    } else if (which == 2) {
        NEED(get_u32(b, &k), "k");
        st = rm_expmath_pell_nth(n, k, &ox, &oy, &d);
    } else {
        NEED(get_u64(b, &x), "x"); NEED(get_u64(c, &y), "y");
        st = rm_expmath_pell_general_next(n, x, y, &ox, &oy, &d);
    }
    double o[2] = {(double)ox, (double)oy};
    DONE(st, d, numvec(o, 2));
}
SEXP rm_r_pell(SEXP n) { return pell_like(0, n, R_NilValue, R_NilValue); }
SEXP rm_r_pell_negative(SEXP n) { return pell_like(1, n, R_NilValue, R_NilValue); }
SEXP rm_r_pell_nth(SEXP n, SEXP k) { return pell_like(2, n, k, R_NilValue); }
SEXP rm_r_pell_general_next(SEXP n, SEXP x, SEXP y) { return pell_like(3, n, x, y); }

SEXP rm_r_pell_general(SEXP n, SEXP c, SEXP len)
{
    detail_t d; uint64_t nv; int64_t cv; size_t pairs, count = 0;
    NEED(get_u64(n, &nv), "n"); NEED(get_i64(c, &cv), "c"); NEED(get_size(len, &pairs), "out");
    uint64_t *buf = ubuf(2 * pairs + 2);
    int32_t st = rm_expmath_pell_general(nv, cv, buf, pairs, &count, &d);
    FAIL_IF(st, d);
    size_t k = count < pairs ? count : pairs;
    double *o = dbuf(2 * k + 1);
    o[0] = (double)count;
    from_u(buf, 2 * k, o + 1);
    return wrap(0, &d, numvec(o, 2 * k + 1));
}

SEXP rm_r_pade(SEXP c, SEXP m, SEXP n, SEXP work)
{
    detail_t d; const double *cv; size_t nc, nm, nn, nw;
    NEED(get_dvec(c, &cv, &nc), "c"); NEED(get_size(m, &nm), "num"); NEED(get_size(n, &nn), "den");
    NEED(get_size(work, &nw), "work");
    double *o = dbuf(nm + nn + 2), *w = dbuf(nw);
    int32_t st = rm_expmath_pade(cv, nc, o, nm + 1, o + nm + 1, nn + 1, w, nw, &d);
    DONE(st, d, numvec(o, nm + nn + 2));
}

SEXP rm_r_pade_eval(SEXP num, SEXP den, SEXP x)
{
    detail_t d; const double *a, *b; size_t na, nb; double xv, v = 0.0;
    NEED(get_dvec(num, &a, &na), "num"); NEED(get_dvec(den, &b, &nb), "den"); NEED(get_dbl(x, &xv), "x");
    int32_t st = rm_expmath_pade_eval(a, na, b, nb, xv, &v, &d);
    DONE(st, d, numvec(&v, 1));
}

SEXP rm_r_pslq(SEXP x, SEXP maxc, SEXP maxit, SEXP rlen)
{
    detail_t d; const double *xv; size_t nx, nr; int64_t mc; uint32_t mi, iters = 0;
    NEED(get_dvec(x, &xv, &nx), "x"); NEED(get_i64(maxc, &mc), "max_coeff");
    NEED(get_u32(maxit, &mi), "max_iter"); NEED(get_size(rlen, &nr), "rel");
    int64_t *rel = ibuf(nr);
    int32_t st = rm_expmath_pslq(xv, nx, mc, mi, rel, nr, &iters, &d);
    FAIL_IF(st, d);
    double *o = dbuf(nr + 1);
    from_i(rel, nr, o); o[nr] = (double)iters;
    return wrap(0, &d, numvec(o, nr + 1));
}

SEXP rm_r_lll_reduce(SEXP basis, SEXP dim)
{
    detail_t d; int64_t *b; size_t nb, dm; uint32_t swaps = 0;
    NEED(get_ivec(basis, &b, &nb), "basis"); NEED(get_size(dim, &dm), "dim");
    int32_t st = rm_expmath_lll_reduce(b, nb, dm, &swaps, &d);
    FAIL_IF(st, d);
    double *o = dbuf(nb + 1);
    from_i(b, nb, o); o[nb] = (double)swaps;
    return wrap(0, &d, numvec(o, nb + 1));
}

SEXP rm_r_find_poly(SEXP x, SEXP maxc, SEXP maxit, SEXP clen)
{
    detail_t d; double xv; int64_t mc; uint32_t mi; size_t nc;
    NEED(get_dbl(x, &xv), "x"); NEED(get_i64(maxc, &mc), "max_coeff");
    NEED(get_u32(maxit, &mi), "max_iter"); NEED(get_size(clen, &nc), "coeffs");
    int64_t *c = ibuf(nc);
    int32_t st = rm_expmath_find_poly(xv, mc, mi, c, nc, &d);
    FAIL_IF(st, d);
    double *o = dbuf(nc);
    from_i(c, nc, o);
    return wrap(0, &d, numvec(o, nc));
}

SEXP rm_r_identify_linear(SEXP x, SEXP basis, SEXP maxc, SEXP maxit, SEXP clen)
{
    detail_t d; double xv; const double *bv; size_t nb, nc; int64_t mc; uint32_t mi;
    NEED(get_dbl(x, &xv), "x"); NEED(get_dvec(basis, &bv, &nb), "basis");
    NEED(get_i64(maxc, &mc), "max_coeff"); NEED(get_u32(maxit, &mi), "max_iter");
    NEED(get_size(clen, &nc), "coeffs");
    int64_t *c = ibuf(nc);
    int32_t st = rm_expmath_identify_linear(xv, bv, nb, mc, mi, c, nc, &d);
    FAIL_IF(st, d);
    double *o = dbuf(nc);
    from_i(c, nc, o);
    return wrap(0, &d, numvec(o, nc));
}

static SEXP series(int which, SEXP f, SEXP len)
{
    detail_t d; const double *fv; size_t nf, no; int32_t st;
    NEED(get_dvec(f, &fv, &nf), "f"); NEED(get_size(len, &no), "out");
    double *o = dbuf(no);
    if (which == 0) {
        st = rm_expmath_series_reciprocal(fv, nf, o, no, &d);
    } else if (which == 1) {
        st = rm_expmath_series_exp(fv, nf, o, no, &d);
    } else {
        st = rm_expmath_series_log(fv, nf, o, no, &d);
    }
    DONE(st, d, numvec(o, no));
}
SEXP rm_r_series_reciprocal(SEXP f, SEXP n) { return series(0, f, n); }
SEXP rm_r_series_exp(SEXP f, SEXP n) { return series(1, f, n); }
SEXP rm_r_series_log(SEXP f, SEXP n) { return series(2, f, n); }

SEXP rm_r_hermite_normal_form(SEXP a, SEXP cols)
{
    detail_t d; int64_t *m; size_t na, nc, rank = 0;
    NEED(get_ivec(a, &m, &na), "a"); NEED(get_size(cols, &nc), "cols");
    int32_t st = rm_expmath_hermite_normal_form(m, na, nc, &rank, &d);
    FAIL_IF(st, d);
    double *o = dbuf(na + 1);
    from_i(m, na, o); o[na] = (double)rank;
    return wrap(0, &d, numvec(o, na + 1));
}

SEXP rm_r_smith_normal_form(SEXP a, SEXP cols, SEXP dlen)
{
    detail_t d; int64_t *m; size_t na, nc, nd, rank = 0;
    NEED(get_ivec(a, &m, &na), "a"); NEED(get_size(cols, &nc), "cols"); NEED(get_size(dlen, &nd), "diag");
    int64_t *dg = ibuf(nd);
    int32_t st = rm_expmath_smith_normal_form(m, na, nc, dg, nd, &rank, &d);
    FAIL_IF(st, d);
    double *o = dbuf(na + nd + 1);
    from_i(m, na, o); from_i(dg, nd, o + na); o[na + nd] = (double)rank;
    return wrap(0, &d, numvec(o, na + nd + 1));
}

SEXP rm_r_integer_kernel(SEXP a, SEXP cols, SEXP klen)
{
    detail_t d; int64_t *m; size_t na, nc, nk, count = 0;
    NEED(get_ivec(a, &m, &na), "a"); NEED(get_size(cols, &nc), "cols"); NEED(get_size(klen, &nk), "kernel");
    int64_t *k = ibuf(nk);
    int32_t st = rm_expmath_integer_kernel(m, na, nc, k, nk, &count, &d);
    FAIL_IF(st, d);
    double *o = dbuf(nk + 1);
    from_i(k, nk, o); o[nk] = (double)count;
    return wrap(0, &d, numvec(o, nk + 1));
}

SEXP rm_r_solve_integer(SEXP a, SEXP cols, SEXP b, SEXP xlen)
{
    detail_t d; int64_t *m, *bv; size_t na, nc, nb, nx;
    NEED(get_ivec(a, &m, &na), "a"); NEED(get_size(cols, &nc), "cols");
    NEED(get_ivec(b, &bv, &nb), "b"); NEED(get_size(xlen, &nx), "x");
    int64_t *x = ibuf(nx);
    int32_t st = rm_expmath_solve_integer(m, na, nc, bv, nb, x, nx, &d);
    FAIL_IF(st, d);
    double *o = dbuf(nx);
    from_i(x, nx, o);
    return wrap(0, &d, numvec(o, nx));
}

SEXP rm_r_simplest_between(SEXP p1, SEXP q1, SEXP p2, SEXP q2)
{
    detail_t d; int64_t a, c, p = 0; uint32_t b, e, q = 0;
    NEED(get_i64(p1, &a), "p1"); NEED(get_u32(q1, &b), "q1");
    NEED(get_i64(p2, &c), "p2"); NEED(get_u32(q2, &e), "q2");
    int32_t st = rm_expmath_simplest_between(a, b, c, e, &p, &q, &d);
    double o[2] = {(double)p, (double)q};
    DONE(st, d, numvec(o, 2));
}

SEXP rm_r_farey_neighbors(SEXP p, SEXP q, SEXP n)
{
    detail_t d; int64_t pv, ln = 0, rn = 0; uint32_t qv, nv, ld = 0, rd = 0;
    NEED(get_i64(p, &pv), "p"); NEED(get_u32(q, &qv), "q"); NEED(get_u32(n, &nv), "n");
    int32_t st = rm_expmath_farey_neighbors(pv, qv, nv, &ln, &ld, &rn, &rd, &d);
    double o[4] = {(double)ln, (double)ld, (double)rn, (double)rd};
    DONE(st, d, numvec(o, 4));
}

SEXP rm_r_quadratic_cf(SEXP p, SEXP q, SEXP dd, SEXP len)
{
    detail_t d; int64_t pv, qv; uint64_t dv; size_t nt, k = 0, period = 0;
    NEED(get_i64(p, &pv), "p"); NEED(get_i64(q, &qv), "q");
    NEED(get_u64(dd, &dv), "d"); NEED(get_size(len, &nt), "terms");
    int64_t *t = ibuf(nt);
    int32_t st = rm_expmath_quadratic_cf(pv, qv, dv, t, nt, &k, &period, &d);
    FAIL_IF(st, d);
    size_t w = k + period < nt ? k + period : nt;
    double *o = dbuf(w + 2);
    o[0] = (double)k; o[1] = (double)period;
    from_i(t, w, o + 2);
    return wrap(0, &d, numvec(o, w + 2));
}

#define CALL(name, n) {"rm_r_" #name, (DL_FUNC)&rm_r_##name, n}
static const R_CallMethodDef calls[] = {
    CALL(version, 0), CALL(constant, 1), CALL(constant_dd, 1), CALL(cf_terms, 2),
    CALL(convergents, 3), CALL(cf_value, 1), CALL(best_rational, 2), CALL(rational_within, 2),
    CALL(sqrt_cf, 2), CALL(pell, 1), CALL(pell_negative, 1), CALL(pell_nth, 2),
    CALL(pell_general_next, 3), CALL(pell_general, 3), CALL(pade, 4), CALL(pade_eval, 3),
    CALL(pslq, 4), CALL(lll_reduce, 2), CALL(find_poly, 4), CALL(identify_linear, 5),
    CALL(series_reciprocal, 2), CALL(series_exp, 2), CALL(series_log, 2),
    CALL(hermite_normal_form, 2), CALL(smith_normal_form, 3), CALL(integer_kernel, 3),
    CALL(solve_integer, 4), CALL(simplest_between, 4), CALL(farey_neighbors, 3),
    CALL(quadratic_cf, 4), {NULL, NULL, 0}};

void R_init_ricemathexpmath(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
