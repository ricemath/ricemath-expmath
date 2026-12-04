#include <math.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_expmath.h"

enum { CAP = 16382 };
static ExcelCallback callback;
static _Thread_local XLOPER12 result, cells[CAP + 2];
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
static void number(size_t i, double x) { if (i < CAP + 2U) { cells[i].xltype = xltypeNum; cells[i].val.num = x; } } // NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations.
static XLOPER12 *row(size_t n) {
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)n; return &result;
}
static int read_range(XLOPER12 *input, int64_t *a, size_t *n) {
    XLOPER12 multi = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel(xlCoerce, &multi, 2, args) != xlretSuccess) { return 0; }
    int ok = (multi.xltype & 0xFFFU) == xltypeMulti && multi.val.array.rows > 0 && multi.val.array.columns > 0;
    size_t count = ok ? (size_t)multi.val.array.rows * (size_t)multi.val.array.columns : 0;
    ok = ok && count <= CAP && multi.val.array.lparray != NULL;
    for (size_t i = 0; ok && i < count; ++i) {
        const XLOPER12 *v = &multi.val.array.lparray[i];
        ok = v->xltype == xltypeNum && integer(v->val.num, -0x1p63, 0x1p63) && v->val.num < 0x1p63;
        if (ok) { a[i] = (int64_t)v->val.num; }
    }
    XLOPER12 *release[] = {&multi}; (void)excel(xlFree, NULL, 1, release);
    *n = count; return ok;
}
static XLOPER12 *shape_BB(double x, double capacity) {
    if (!integer(capacity, 1, CAP)) { return error(RM_EXPMATH_INVALID_INPUT); }
    int64_t a[CAP]; size_t n = 0; int32_t complete = 0;
    int32_t code = rm_expmath_cf_terms(x, a, (size_t)capacity, &n, &complete, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)n); number(1, (double)complete);
    for (size_t i = 0; i < n && i < CAP; ++i) { number(i + 2, (double)a[i]); }
    return row(n + 2);
}
static XLOPER12 *shape_QBB(XLOPER12 *input, double plen, double qlen) {
    int64_t a[CAP]; int64_t p[CAP / 2]; int64_t q[CAP / 2]; size_t n = 0;
    if (!read_range(input, a, &n) || n > CAP / 2U || plen != (double)n || qlen != (double)n) { return error(RM_EXPMATH_INVALID_INPUT); }
    int32_t code = rm_expmath_convergents(a, n, p, n, q, n, NULL);
    if (code != 0) { return error(code); }
    for (size_t i = 0; i < n && i < CAP / 2U; ++i) { number(i, (double)p[i]); number(i + n, (double)q[i]); }
    return row(2 * n);
}
static XLOPER12 *shape_Q(XLOPER12 *input) {
    int64_t a[CAP]; size_t n = 0; double out = 0;
    if (!read_range(input, a, &n)) { return error(RM_EXPMATH_INVALID_INPUT); }
    int32_t code = rm_expmath_cf_value(a, n, &out, NULL);
    if (code != 0) { return error(code); }
    result.xltype = xltypeNum; result.val.num = out; return &result;
}
static XLOPER12 *shape_QB(XLOPER12 *input, double dim) {
    int64_t a[CAP]; size_t n = 0; uint32_t swaps = 0;
    if (!read_range(input, a, &n) || !integer(dim, 1, 8)) { return error(RM_EXPMATH_INVALID_INPUT); }
    int32_t code = rm_expmath_lll_reduce(a, n, (size_t)dim, &swaps, NULL);
    if (code != 0) { return error(code); }
    number(0, (double)swaps);
    for (size_t i = 0; i < n && i < CAP; ++i) { number(i + 1, (double)a[i]); }
    return row(n + 1);
}
#define BB_ARGS double x, double y
#define BB_PASS x, y
#define QBB_ARGS XLOPER12 *x, double y, double z
#define QBB_PASS x, y, z
#define Q_ARGS XLOPER12 *x
#define Q_PASS x
#define QB_ARGS XLOPER12 *x, double y
#define QB_PASS x, y
#define UDF(fn, id, shape, help) XLL_EXPORT XLOPER12 *WINAPI xll_##fn(shape##_ARGS);  /* NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations. */ \
    XLOPER12 *WINAPI xll_##fn(shape##_ARGS) { return shape_##shape(shape##_PASS); } // NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations.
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
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); // NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations.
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
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) { // NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations.
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error(RM_EXPMATH_UNKNOWN_ERROR); }
    result = text("ricemath expmath", name); return &result;
}
