#include <stdio.h>
#include <string.h>
#include <math.h>
#include <stdint.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "ricemath_expmath.h"

static unsigned registrations[64], failures, frees, coerces;
static int text_equal(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s);
    if (v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
static void check(int ok) { if (!ok) { ++failures; } }
static uint64_t bits(double x) { uint64_t u = 0; memcpy(&u, &x, sizeof u); return u; }
#include "replay.inc"
static int is_registered(size_t i, const XLOPER12 *proc, const XLOPER12 *kinds, const XLOPER12 *name) {
    char text[96]; char upper[64]; size_t n = strlen(udfs[i].name);
    for (size_t j = 0; j <= n; ++j) { upper[j] = (char)(udfs[i].name[j] >= 'a' && udfs[i].name[j] <= 'z' ? udfs[i].name[j] - 32 : udfs[i].name[j]); }
    (void)snprintf(text, sizeof text, "EXPMATH.%s", upper);
    if (!text_equal(name, text)) { return 0; }
    (void)snprintf(text, sizeof text, "xll_%s", udfs[i].name);
    int ok = text_equal(proc, text);
    (void)snprintf(text, sizeof text, "Q%s$", udfs[i].shape);
    check(ok && text_equal(kinds, text)); return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR path[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = path; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { ++coerces; *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { return 1; }
    for (size_t i = 0; i < UDFS; ++i) {
        if (is_registered(i, args[1], args[2], args[3])) {
            ++registrations[i];
            check(text_equal(args[6], "ricemath expmath") && args[9]->val.str[0] > 0);
            out->xltype = xltypeNum; out->val.num = (double)(i + 1); return xlretSuccess;
        }
    }
    return 1;
}
typedef XLOPER12 *(*Terms)(double, double);
typedef XLOPER12 *(*Convergents)(XLOPER12 *, double, double);
typedef XLOPER12 *(*Value)(XLOPER12 *);
typedef XLOPER12 *(*Reduce)(XLOPER12 *, double);
static void row_equal(const XLOPER12 *v, const double *values, size_t n) {
    check(v != NULL && v->xltype == xltypeMulti);
    if (v == NULL || v->xltype != xltypeMulti) { return; }
    check(v->val.array.rows == 1 && v->val.array.columns == (int)n);
    if (v->val.array.columns != (int)n) { return; }
    for (size_t i = 0; i < n; ++i) {
        check(v->val.array.lparray[i].xltype == xltypeNum);
        check(bits(v->val.array.lparray[i].val.num) == bits(values[i]));
    }
}
static void error_equal(const XLOPER12 *v) { check(v->xltype == xltypeErr && v->val.err == xlerrNum); }
static void load(void *dest, HMODULE dll, const char *name, size_t n) {
    FARPROC address = GetProcAddress(dll, name);
    memcpy(dest, (const void *)&address, n);
}
/* Every C export of the header in scope (no f32 copy, no constant, no error helper) needs a UDF row. */
static void check_exports(void) {
    static const char prefix[] = "int32_t rm_expmath_"; char line[512];
    FILE *header = fopen("capi/include/ricemath_expmath.h", "r");
    check(header != NULL);
    if (header == NULL) { return; }
    while (fgets(line, sizeof line, header) != NULL) {
        char *name = line + sizeof prefix - 1; char *paren = strchr(line, '(');
        if (strncmp(line, prefix, sizeof prefix - 1) != 0 || paren == NULL) { continue; }
        *paren = '\0'; size_t n = strlen(name); int found = 0;
        if ((n > 4 && strcmp(name + n - 4, "_f32") == 0) || strncmp(name, "constant", 8) == 0 || strncmp(name, "error_", 6) == 0) { continue; }
        /* The forms of this language come with its own task (docs/language-coverage.md). */
        if ((n > 6 && strcmp(name + n - 6, "_ratio") == 0) || (n > 4 && strcmp(name + n - 4, "_i64") == 0)) { continue; }
        for (size_t i = 0; i < UDFS; ++i) { found |= strcmp(udfs[i].name, name) == 0; }
        if (!found) { (void)printf("no UDF row for rm_expmath_%s\n", name); check(0); }
    }
    (void)fclose(header);
}
static void expect_row(int32_t code, const XLOPER12 *r, const double *e, size_t n) {
    if (code != 0) { check(r != NULL && r->xltype == xltypeErr); }
    else if (n == 1 && r != NULL && r->xltype == xltypeNum) { check(bits(r->val.num) == bits(e[0])); }
    else { row_equal(r, e, n); }
}
/* The C call runs first; the expected row is read after it. */
#define expect(code, r, e, n) do { int32_t c_ = (code); const XLOPER12 *r_ = (r); expect_row(c_, r_, (e), (n)); } while (0)
static const XLOPER12 *udf(HMODULE dll, size_t f, const Arg *a) {
    char name[64]; (void)snprintf(name, sizeof name, "xll_%s", udfs[f].name);
    used = 0; return dispatch(&udfs[f], GetProcAddress(dll, name), a);
}
#include "docs.inc"
/* One valid input for each scalar-argument UDF and three range UDFs, compared with the C bits. */
static void c_bits(HMODULE dll) {
    uint64_t x = 0; uint64_t y = 0; int64_t p = 0; int64_t p2 = 0; uint32_t q = 0; uint32_t q2 = 0; double e[8] = {0}; Arg a[5] = {0};
    a[0] = plain(61); expect(rm_expmath_pell(61, &x, &y, NULL), udf(dll, 17, a), (e[0] = (double)x, e[1] = (double)y, e), 2);
    a[0] = plain(5); expect(rm_expmath_pell_negative(5, &x, &y, NULL), udf(dll, 19, a), (e[0] = (double)x, e[1] = (double)y, e), 2);
    a[0] = plain(7); a[1] = plain(3); expect(rm_expmath_pell_nth(7, 3, &x, &y, NULL), udf(dll, 20, a), (e[0] = (double)x, e[1] = (double)y, e), 2);
    a[0] = plain(2); a[1] = plain(3); a[2] = plain(2);
    expect(rm_expmath_pell_general_next(2, 3, 2, &x, &y, NULL), udf(dll, 22, a), (e[0] = (double)x, e[1] = (double)y, e), 2);
    a[0] = plain(1); a[1] = plain(2); a[2] = plain(5);
    expect(rm_expmath_farey_neighbors(1, 2, 5, &p, &q, &p2, &q2, NULL), udf(dll, 23, a),
           (e[0] = (double)p, e[1] = (double)q, e[2] = (double)p2, e[3] = (double)q2, e), 4);
    a[0] = plain(1); a[1] = plain(3); a[2] = plain(1); a[3] = plain(2);
    expect(rm_expmath_simplest_between(1, 3, 1, 2, &p, &q, NULL), udf(dll, 24, a), (e[0] = (double)p, e[1] = (double)q, e), 2);
    a[0] = plain(0.3333); a[1] = plain(10); expect(rm_expmath_best_rational(0.3333, 10, &p, &q, NULL), udf(dll, 25, a), (e[0] = (double)p, e[1] = (double)q, e), 2);
    a[1] = plain(0.01); expect(rm_expmath_rational_within(0.3333, 0.01, &p, &q, NULL), udf(dll, 26, a), (e[0] = (double)p, e[1] = (double)q, e), 2);
    uint64_t t[4] = {0}; size_t period = 0; a[0] = plain(7); a[1] = plain(4);
    expect(rm_expmath_sqrt_cf(7, t, 4, &x, &period, NULL), udf(dll, 16, a),
           (e[0] = (double)x, e[1] = (double)period, e[2] = (double)t[0], e[3] = (double)t[1], e[4] = (double)t[2], e[5] = (double)t[3], e), 6);
    int64_t c[3] = {0}; size_t k = 0; uint64_t zero = 0; (void)zero;
    a[0] = plain(0); a[1] = plain(1); a[2] = plain(2); a[3] = plain(3);
    expect(rm_expmath_quadratic_cf(0, 1, 2, c, 3, &k, &period, NULL), udf(dll, 18, a),
           (e[0] = (double)k, e[1] = (double)period, e[2] = (double)c[0], e[3] = (double)c[1], e[4] = (double)c[2], e), 5);
    a[0] = plain(1.4142135623730951); a[1] = plain(100); a[2] = plain(1000); a[3] = plain(3);
    expect(rm_expmath_find_poly(1.4142135623730951, 100, 1000, c, 3, NULL), udf(dll, 14, a), (e[0] = (double)c[0], e[1] = (double)c[1], e[2] = (double)c[2], e), 3);
    int64_t m[4] = {2, 4, 6, 8}; const double cellsv[4] = {2, 4, 6, 8}; size_t out = 0;
    a[0] = range(cellsv, 4, 0); a[1] = plain(2);
    expect(rm_expmath_hermite_normal_form(m, 4, 2, &out, NULL), udf(dll, 4, a),
           (e[0] = (double)out, e[1] = (double)m[0], e[2] = (double)m[1], e[3] = (double)m[2], e[4] = (double)m[3], e), 5);
    const double s[3] = {0, 1, 0.5}; double o[3] = {0}; a[0] = range(s, 3, 0);
    expect(rm_expmath_series_exp(s, 3, o, 3, NULL), udf(dll, 11, a), o, 3);
    const double num[2] = {1, 1}; const double den[2] = {1, 0.5}; double value = 0;
    a[0] = range(num, 2, 0); a[1] = range(den, 2, 1); a[2] = plain(0.5); used = 0;
    expect(rm_expmath_pade_eval(num, 2, den, 2, 0.5, &value, NULL), udf(dll, 9, a), &value, 1);
}
int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 2; }
    int (WINAPI *open_xll)(void); int (WINAPI *close_xll)(void);
    Terms terms; Convergents conv; Value value; Reduce reduce;
    const char *(*version)(void);
#define LOAD(var, name) load((void *)&(var), dll, name, sizeof(var))
    LOAD(version, "xll_version");
    LOAD(open_xll, "xlAutoOpen"); LOAD(close_xll, "xlAutoClose");
    LOAD(terms, "xll_cf_terms"); LOAD(conv, "xll_convergents"); LOAD(value, "xll_cf_value"); LOAD(reduce, "xll_lll_reduce");
#undef LOAD
    if (open_xll == NULL || close_xll == NULL || terms == NULL || conv == NULL || value == NULL || reduce == NULL) { return 2; }
    /* Given the diagnostic export, when called twice, then the C version text is preserved. */
    check(version != NULL);
    if (version != NULL) {
        check(strcmp(version(), rm_expmath_version()) == 0);
        check(strcmp(version(), rm_expmath_version()) == 0);
    }
    check(open_xll() == 1);
    for (size_t i = 0; i < UDFS; ++i) { check(registrations[i] == 1); }
    check_docs(dll);
    if (strcmp(argv[2], "--docs-only") == 0) {
        check(close_xll() == 1); (void)FreeLibrary(dll); return failures == 0 ? 0 : 1;
    }
    check_exports(); c_bits(dll);
    int64_t a[4] = {1, 2, 3, 4}; int64_t p[4]; int64_t q[4]; size_t n = 0; int32_t complete = 0;
    check(rm_expmath_cf_terms(1.5, a, 4, &n, &complete, NULL) == 0);
    double expected[16] = {(double)n, (double)complete};
    for (size_t i = 0; i < n && i < 4; ++i) { expected[i + 2] = (double)a[i]; }
    row_equal(terms(1.5, 4), expected, n + 2); error_equal(terms(NAN, 4)); error_equal(terms(1, 0));
    XLOPER12 cells[4] = {0}; XLOPER12 rng = {0};
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = (double)(i + 1); a[i] = (int64_t)(i + 1); }
    rng.xltype = xltypeMulti; rng.val.array.lparray = cells; rng.val.array.rows = 2; rng.val.array.columns = 2;
    double out = 0;
    check(rm_expmath_cf_value(a, 4, &out, NULL) == 0);
    const XLOPER12 *v = value(&rng); check(v->xltype == xltypeNum && bits(out) == bits(v->val.num));
    check(rm_expmath_convergents(a, 4, p, 4, q, 4, NULL) == 0);
    for (size_t i = 0; i < 4; ++i) { expected[i] = (double)p[i]; expected[i + 4] = (double)q[i]; }
    row_equal(conv(&rng, 4, 4), expected, 8); error_equal(conv(&rng, 3, 4));
    cells[1].val.num = 0; error_equal(value(&rng)); cells[1].val.num = 2;
    uint32_t swaps = 0;
    check(rm_expmath_lll_reduce(a, 4, 2, &swaps, NULL) == 0); expected[0] = (double)swaps;
    for (size_t i = 0; i < 4; ++i) { expected[i + 1] = (double)a[i]; }
    row_equal(reduce(&rng, 2), expected, 5); error_equal(reduce(&rng, 0));
    cells[0].val.num = 1.5; error_equal(value(&rng));
    error_equal(terms(1, 1.5)); error_equal(reduce(&rng, 9));
    rng.val.array.rows = -1; error_equal(value(&rng)); rng.val.array.rows = 2;
    XLOPER12 overflow[4] = {0};
    memcpy(overflow, cells, sizeof overflow); rng.val.array.lparray = overflow;
    overflow[0].val.num = 0; overflow[1].val.num = 0x1p62; overflow[2].val.num = 0x1p62; overflow[3].val.num = 0x1p62;
    error_equal(conv(&rng, 4, 4));
    check(coerces > 0 && frees >= coerces + 1); check(close_xll() == 1);
    replay(dll, argv[2]);
    (void)printf("XLL: %u registrations and UDF comparisons, %u failures\n", (unsigned)UDFS, failures);
    (void)FreeLibrary(dll); return failures == 0 ? 0 : 1;
}
