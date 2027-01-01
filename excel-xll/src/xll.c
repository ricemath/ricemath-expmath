#include <math.h>
#include <string.h>
#include <stdint.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_expmath.h"

enum { CAP = 16382 };
#define INVALID RM_EXPMATH_INVALID_INPUT
static ExcelCallback callback;
static _Thread_local XLOPER12 result, cells[CAP + 2];
static _Thread_local int64_t ipool[CAP];
static _Thread_local uint64_t upool[CAP];
static _Thread_local double fpool[CAP];
static int excel(int fn, XLOPER12 *out, int n, XLOPER12 **args) {
    return callback == NULL ? 1 : callback(fn, n, args, out);
}
static XLOPER12 *error(int32_t code) {
    int32_t kind = rm_expmath_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_EXPMATH_INVALID_INPUT || kind == RM_EXPMATH_NO_VALUE ? xlerrNum : xlerrValue;
    return &result;
}
static int integer(double x, double lo, double hi) { return x >= lo && x <= hi && trunc(x) == x; }
/* An integer argument that a double cannot hold exactly (above 2^53) is invalid. */
static int i64ok(double x) { return integer(x, -0x1p53, 0x1p53); }
static int u64ok(double x) { return integer(x, 0, 0x1p53); }
static int u32ok(double x) { return integer(x, 0, 4294967295.0); }
static int size(double x, size_t *n) { *n = 0; if (!integer(x, 0, CAP)) { return 0; } *n = (size_t)x; return 1; }
static void number(size_t i, double x) { if (i < CAP + 2U) { cells[i].xltype = xltypeNum; cells[i].val.num = x; } }
static XLOPER12 *row(size_t n) {
    if (n > CAP + 2U) { return error(INVALID); }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)n; return &result;
}
static XLOPER12 *scalar(double x) { result.xltype = xltypeNum; result.val.num = x; return &result; }
static void ints(size_t at, const int64_t *v, size_t n) { for (size_t i = 0; i < n; ++i) { number(at + i, (double)v[i]); } }
static void uints(size_t at, const uint64_t *v, size_t n) { for (size_t i = 0; i < n; ++i) { number(at + i, (double)v[i]); } }
static void floats(size_t at, const double *v, size_t n) { for (size_t i = 0; i < n; ++i) { number(at + i, v[i]); } }
static int read_cells(XLOPER12 *input, double *a, size_t room, size_t *n) {
    XLOPER12 multi = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel(xlCoerce, &multi, 2, args) != xlretSuccess) { return 0; }
    int ok = (multi.xltype & 0xFFFU) == xltypeMulti && multi.val.array.rows > 0 && multi.val.array.columns > 0;
    size_t count = ok ? (size_t)multi.val.array.rows * (size_t)multi.val.array.columns : 0;
    ok = ok && count <= room && multi.val.array.lparray != NULL;
    for (size_t i = 0; ok && i < count; ++i) {
        const XLOPER12 *v = &multi.val.array.lparray[i];
        ok = v->xltype == xltypeNum;
        if (ok) { a[i] = v->val.num; }
    }
    XLOPER12 *release[] = {&multi}; (void)excel(xlFree, NULL, 1, release);
    *n = count; return ok;
}
static int read_ints(XLOPER12 *input, int64_t *a, size_t room, size_t *n) {
    static _Thread_local double d[CAP];
    int ok = read_cells(input, d, room, n);
    for (size_t i = 0; ok && i < *n; ++i) {
        ok = integer(d[i], -0x1p63, 0x1p63) && d[i] < 0x1p63;
        if (ok) { a[i] = (int64_t)d[i]; }
    }
    return ok;
}
static int read_range(XLOPER12 *input, int64_t *a, size_t *n) { return read_ints(input, a, CAP, n); }
static XLOPER12 *call_cf_terms(double x, double capacity) {
    if (!integer(capacity, 1, CAP)) { return error(INVALID); }
    int64_t a[CAP]; size_t n = 0; int32_t complete = 0;
    int32_t code = rm_expmath_cf_terms(x, a, (size_t)capacity, &n, &complete, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)n); number(1, (double)complete);
    for (size_t i = 0; i < n && i < CAP; ++i) { number(i + 2, (double)a[i]); }
    return row(n + 2);
}
static XLOPER12 *call_convergents(XLOPER12 *input, double plen, double qlen) {
    int64_t a[CAP]; int64_t p[CAP / 2]; int64_t q[CAP / 2]; size_t n = 0;
    if (!read_range(input, a, &n) || n > CAP / 2U || plen != (double)n || qlen != (double)n) { return error(INVALID); }
    int32_t code = rm_expmath_convergents(a, n, p, n, q, n, NULL);
    if (code != 0) { return error(code); }
    for (size_t i = 0; i < n && i < CAP / 2U; ++i) { number(i, (double)p[i]); number(i + n, (double)q[i]); }
    return row(2 * n);
}
static XLOPER12 *call_cf_value(XLOPER12 *input) {
    int64_t a[CAP]; size_t n = 0; double out = 0;
    if (!read_range(input, a, &n)) { return error(INVALID); }
    int32_t code = rm_expmath_cf_value(a, n, &out, NULL);
    return code != 0 ? error(code) : scalar(out);
}
static XLOPER12 *call_lll_reduce(XLOPER12 *input, double dim) {
    int64_t a[CAP]; size_t n = 0; uint32_t swaps = 0;
    if (!read_range(input, a, &n) || !integer(dim, 1, 8)) { return error(INVALID); }
    int32_t code = rm_expmath_lll_reduce(a, n, (size_t)dim, &swaps, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)swaps);
    for (size_t i = 0; i < n && i < CAP; ++i) { number(i + 1, (double)a[i]); }
    return row(n + 1);
}
static XLOPER12 *call_hermite_normal_form(XLOPER12 *x, double y) {
    size_t n = 0; size_t cols = 0; size_t out = 0;
    if (!read_range(x, ipool, &n) || !size(y, &cols)) { return error(INVALID); }
    int32_t code = rm_expmath_hermite_normal_form(ipool, n, cols, &out, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)out); ints(1, ipool, n); return row(n + 1);
}
static XLOPER12 *call_smith_normal_form(XLOPER12 *x, double y, double z) {
    size_t n = 0; size_t cols = 0; size_t len = 0; size_t out = 0;
    if (!read_range(x, ipool, &n) || !size(y, &cols) || !size(z, &len) || len > CAP - n) { return error(INVALID); }
    memset(ipool + n, 0, len * sizeof ipool[0]);
    int32_t code = rm_expmath_smith_normal_form(ipool, n, cols, ipool + n, len, &out, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)out); ints(1, ipool + n, len); ints(1 + len, ipool, n); return row(1 + len + n);
}
static XLOPER12 *call_integer_kernel(XLOPER12 *x, double y, double z) {
    size_t n = 0; size_t cols = 0; size_t len = 0; size_t out = 0;
    if (!read_range(x, ipool, &n) || !size(y, &cols) || !size(z, &len) || len > CAP - n) { return error(INVALID); }
    memset(ipool + n, 0, len * sizeof ipool[0]);
    int32_t code = rm_expmath_integer_kernel(ipool, n, cols, ipool + n, len, &out, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)out); ints(1, ipool + n, len); return row(1 + len);
}
static XLOPER12 *call_solve_integer(XLOPER12 *x, double y, XLOPER12 *z, double w) {
    size_t n = 0; size_t m = 0; size_t cols = 0; size_t len = 0;
    if (!read_range(x, ipool, &n) || !read_ints(z, ipool + n, CAP - n, &m) || !size(y, &cols) || !size(w, &len) || len > CAP - n - m) { return error(INVALID); }
    memset(ipool + n + m, 0, len * sizeof ipool[0]);
    int32_t code = rm_expmath_solve_integer(ipool, n, cols, ipool + n, m, ipool + n + m, len, NULL);
    if (code != 0) { return error(code); }
    ints(0, ipool + n + m, len); return row(len);
}
static XLOPER12 *call_pade(XLOPER12 *x, double y, double z, double w) {
    size_t n = 0; size_t nl = 0; size_t dl = 0; size_t wl = 0;
    if (!read_cells(x, fpool, CAP, &n) || !size(y, &nl) || !size(z, &dl) || !size(w, &wl) || nl + dl + wl > CAP - n) { return error(INVALID); }
    double *num = fpool + n; double *den = num + nl; double *work = den + dl;
    memset(num, 0, (nl + dl + wl) * sizeof fpool[0]);
    int32_t code = rm_expmath_pade(fpool, n, num, nl, den, dl, work, wl, NULL);
    if (code != 0) { return error(code); }
    floats(0, num, nl); floats(nl, den, dl); return row(nl + dl);
}
static XLOPER12 *call_pade_eval(XLOPER12 *x, XLOPER12 *y, double z) {
    size_t n = 0; size_t m = 0; double out = 0;
    if (!read_cells(x, fpool, CAP, &n) || !read_cells(y, fpool + n, CAP - n, &m)) { return error(INVALID); }
    int32_t code = rm_expmath_pade_eval(fpool, n, fpool + n, m, z, &out, NULL);
    return code != 0 ? error(code) : scalar(out);
}
typedef int32_t (*SeriesFn)(const double *, size_t, double *, size_t, rm_expmath_error_detail *);
static XLOPER12 *series(XLOPER12 *x, SeriesFn fn) {
    size_t n = 0;
    if (!read_cells(x, fpool, CAP / 2U, &n)) { return error(INVALID); }
    memset(fpool + CAP / 2U, 0, n * sizeof fpool[0]);
    int32_t code = fn(fpool, n, fpool + CAP / 2U, n, NULL);
    if (code != 0) { return error(code); }
    floats(0, fpool + CAP / 2U, n); return row(n);
}
static XLOPER12 *call_series_reciprocal(XLOPER12 *x) { return series(x, rm_expmath_series_reciprocal); }
static XLOPER12 *call_series_exp(XLOPER12 *x) { return series(x, rm_expmath_series_exp); }
static XLOPER12 *call_series_log(XLOPER12 *x) { return series(x, rm_expmath_series_log); }
static XLOPER12 *call_pslq(XLOPER12 *x, double y, double z, double w) {
    size_t n = 0; size_t len = 0; uint32_t iterations = 0;
    if (!read_cells(x, fpool, CAP, &n) || !i64ok(y) || !u32ok(z) || !size(w, &len)) { return error(INVALID); }
    memset(ipool, 0, len * sizeof ipool[0]);
    int32_t code = rm_expmath_pslq(fpool, n, (int64_t)y, (uint32_t)z, ipool, len, &iterations, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)iterations); ints(1, ipool, len); return row(1 + len);
}
static XLOPER12 *call_find_poly(double x, double y, double z, double w) {
    size_t len = 0;
    if (!i64ok(y) || !u32ok(z) || !size(w, &len)) { return error(INVALID); }
    memset(ipool, 0, len * sizeof ipool[0]);
    int32_t code = rm_expmath_find_poly(x, (int64_t)y, (uint32_t)z, ipool, len, NULL);
    if (code != 0) { return error(code); }
    ints(0, ipool, len); return row(len);
}
static XLOPER12 *call_identify_linear(double x, XLOPER12 *y, double z, double w, double v) {
    size_t n = 0; size_t len = 0;
    if (!read_cells(y, fpool, CAP, &n) || !i64ok(z) || !u32ok(w) || !size(v, &len)) { return error(INVALID); }
    memset(ipool, 0, len * sizeof ipool[0]);
    int32_t code = rm_expmath_identify_linear(x, fpool, n, (int64_t)z, (uint32_t)w, ipool, len, NULL);
    if (code != 0) { return error(code); }
    ints(0, ipool, len); return row(len);
}
static XLOPER12 *call_sqrt_cf(double x, double y) {
    size_t len = 0; uint64_t first = 0; size_t period = 0;
    if (!u64ok(x) || !size(y, &len)) { return error(INVALID); }
    memset(upool, 0, len * sizeof upool[0]);
    int32_t code = rm_expmath_sqrt_cf((uint64_t)x, upool, len, &first, &period, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)first); number(1, (double)period); uints(2, upool, len); return row(2 + len);
}
typedef int32_t (*PairFn)(uint64_t, uint64_t *, uint64_t *, rm_expmath_error_detail *);
static XLOPER12 *pair(double x, PairFn fn) {
    uint64_t a = 0; uint64_t b = 0;
    if (!u64ok(x)) { return error(INVALID); }
    int32_t code = fn((uint64_t)x, &a, &b, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)a); number(1, (double)b); return row(2);
}
static XLOPER12 *call_pell(double x) { return pair(x, rm_expmath_pell); }
static XLOPER12 *call_pell_negative(double x) { return pair(x, rm_expmath_pell_negative); }
static XLOPER12 *call_quadratic_cf(double x, double y, double z, double w) {
    size_t len = 0; size_t k = 0; size_t period = 0;
    if (!i64ok(x) || !i64ok(y) || !u64ok(z) || !size(w, &len)) { return error(INVALID); }
    memset(ipool, 0, len * sizeof ipool[0]);
    int32_t code = rm_expmath_quadratic_cf((int64_t)x, (int64_t)y, (uint64_t)z, ipool, len, &k, &period, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)k); number(1, (double)period); ints(2, ipool, len); return row(2 + len);
}
static XLOPER12 *call_pell_nth(double x, double y) {
    uint64_t a = 0; uint64_t b = 0;
    if (!u64ok(x) || !u32ok(y)) { return error(INVALID); }
    int32_t code = rm_expmath_pell_nth((uint64_t)x, (uint32_t)y, &a, &b, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)a); number(1, (double)b); return row(2);
}
static XLOPER12 *call_pell_general(double x, double y, double z) {
    size_t count = 0;
    const size_t half = CAP / 2U;
    if (!u64ok(x) || !i64ok(y) || !integer(z, 0, (double)half)) { return error(INVALID); }
    size_t pairs = (size_t)z;
    if (pairs > CAP / 2U) { return error(INVALID); }
    memset(upool, 0, 2 * pairs * sizeof upool[0]);
    int32_t code = rm_expmath_pell_general((uint64_t)x, (int64_t)y, upool, pairs, &count, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)count); uints(1, upool, 2 * pairs); return row(1 + 2 * pairs);
}
static XLOPER12 *call_pell_general_next(double x, double y, double z) {
    uint64_t a = 0; uint64_t b = 0;
    if (!u64ok(x) || !u64ok(y) || !u64ok(z)) { return error(INVALID); }
    int32_t code = rm_expmath_pell_general_next((uint64_t)x, (uint64_t)y, (uint64_t)z, &a, &b, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)a); number(1, (double)b); return row(2);
}
static XLOPER12 *call_farey_neighbors(double x, double y, double z) {
    int64_t ln = 0; uint32_t ld = 0; int64_t rn = 0; uint32_t rd = 0;
    if (!i64ok(x) || !u32ok(y) || !u32ok(z)) { return error(INVALID); }
    int32_t code = rm_expmath_farey_neighbors((int64_t)x, (uint32_t)y, (uint32_t)z, &ln, &ld, &rn, &rd, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)ln); number(1, (double)ld); number(2, (double)rn); number(3, (double)rd); return row(4);
}
static XLOPER12 *call_simplest_between(double x, double y, double z, double w) {
    int64_t p = 0; uint32_t q = 0;
    if (!i64ok(x) || !u32ok(y) || !i64ok(z) || !u32ok(w)) { return error(INVALID); }
    int32_t code = rm_expmath_simplest_between((int64_t)x, (uint32_t)y, (int64_t)z, (uint32_t)w, &p, &q, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)p); number(1, (double)q); return row(2);
}
static XLOPER12 *call_best_rational(double x, double y) {
    int64_t p = 0; uint32_t q = 0;
    if (!u32ok(y)) { return error(INVALID); }
    int32_t code = rm_expmath_best_rational(x, (uint32_t)y, &p, &q, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)p); number(1, (double)q); return row(2);
}
static XLOPER12 *call_rational_within(double x, double y) {
    int64_t p = 0; uint32_t q = 0;
    int32_t code = rm_expmath_rational_within(x, y, &p, &q, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)p); number(1, (double)q); return row(2);
}
#define B_ARGS double x
#define B_PASS x
#define BB_ARGS double x, double y
#define BB_PASS x, y
#define BBB_ARGS double x, double y, double z
#define BBB_PASS x, y, z
#define BBBB_ARGS double x, double y, double z, double w
#define BBBB_PASS x, y, z, w
#define QBB_ARGS XLOPER12 *x, double y, double z
#define QBB_PASS x, y, z
#define Q_ARGS XLOPER12 *x
#define Q_PASS x
#define QB_ARGS XLOPER12 *x, double y
#define QB_PASS x, y
#define QBBB_ARGS XLOPER12 *x, double y, double z, double w
#define QBBB_PASS x, y, z, w
#define QBQB_ARGS XLOPER12 *x, double y, XLOPER12 *z, double w
#define QBQB_PASS x, y, z, w
#define QQB_ARGS XLOPER12 *x, XLOPER12 *y, double z
#define QQB_PASS x, y, z
#define BQBBB_ARGS double x, XLOPER12 *y, double z, double w, double v
#define BQBBB_PASS x, y, z, w, v
#define UDF(fn, id, shape, help) XLL_EXPORT XLOPER12 *xll_##fn(shape##_ARGS);  \
    XLOPER12 *xll_##fn(shape##_ARGS) { return call_##fn(shape##_PASS); }
#include "udf_list.h"
#undef UDF
typedef struct { const char *proc, *types, *name, *help; } Registration;
#define UDF(fn, id, shape, help) {"xll_" #fn, "Q" #shape "$", "EXPMATH." #id, help},
static const Registration registrations[] = {
#include "udf_list.h"
};
#undef UDF
static XLOPER12 text(const char *s, XCHAR *buf) {
    size_t n = strlen(s); if (n > 255) { n = 255; }
    for (size_t i = 0; i < n; ++i) { buf[i + 1] = (unsigned char)s[i]; }
    buf[0] = (XCHAR)n; XLOPER12 v = {0}; v.xltype = xltypeStr; v.val.str = buf; return v;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof registrations / sizeof registrations[0]; ++i) {
        const Registration *r = &registrations[i]; XCHAR buffers[8][256]; XLOPER12 values[10] = {0};
        const char *strings[] = {r->proc, r->types, r->name, "", "ricemath expmath", "", "", r->help};
        values[0] = module;
        for (size_t j = 0; j < 8; ++j) { size_t slot = j < 4 ? j + 1 : j + 2; values[slot] = text(strings[j], buffers[j]); }
        values[5].xltype = xltypeNum; values[5].val.num = 1;
        XLOPER12 *args[10]; for (size_t j = 0; j < 10; ++j) { args[j] = &values[j]; }
        XLOPER12 out = {0};
        if (excel(xlfRegister, &out, 10, args) != xlretSuccess || out.xltype != xltypeNum) { ok = 0; }
    }
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, NULL, 1, release); return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error(RM_EXPMATH_UNKNOWN_ERROR); }
    result = text("ricemath expmath", name); return &result;
}

/* Native diagnostic, independent of worksheet registration and Excel callbacks. */
XLL_EXPORT const char *xll_version(void);
const char *xll_version(void) { return rm_expmath_version(); }
