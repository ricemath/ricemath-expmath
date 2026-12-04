#include <stdio.h>
#include <string.h>
#include <math.h>
#include <stdint.h>
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_expmath.h"

static unsigned registrations[4], failures, frees, coerces;
static const char *const names[] = {"CF_TERMS", "CONVERGENTS", "CF_VALUE", "LLL_REDUCE"};
static const char *const types[] = {"QBB$", "QQBB$", "QQ$", "QQB$"};
static int text_equal(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s); // NOLINT(misc-include-cleaner): MinGW defines size_t through CRT headers.
    if (v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
static void check(int ok) { if (!ok) { ++failures; } }
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out); // NOLINT(misc-include-cleaner): MinGW provides WINAPI through windows.h.
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR path[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = path; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { ++coerces; *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { return 1; }
    for (size_t i = 0; i < 4; ++i) {
        char name[64]; char proc[64];
        (void)snprintf(name, sizeof name, "EXPMATH.%s", names[i]);
        const char *const procs[] = {"xll_cf_terms", "xll_convergents", "xll_cf_value", "xll_lll_reduce"};
        (void)snprintf(proc, sizeof proc, "%s", procs[i]);
        if (text_equal(args[3], name)) {
            ++registrations[i]; check(text_equal(args[1], proc) && text_equal(args[2], types[i]));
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
static uint64_t bits(double x) { uint64_t u = 0; memcpy(&u, &x, sizeof u); return u; }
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
static void load(void *dest, HMODULE dll, const char *name, size_t n) { // NOLINT(misc-include-cleaner): MinGW provides HMODULE through windows.h.
    FARPROC address = GetProcAddress(dll, name); // NOLINT(misc-include-cleaner): MinGW provides loader declarations through windows.h.
    memcpy(dest, (const void *)&address, n);
}
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[32768]; // NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations.
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 2; } // NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations.
    HMODULE dll = LoadLibraryW(path); // NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations.
    if (dll == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 2; } // NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations.
    int (WINAPI *open_xll)(void); int (WINAPI *close_xll)(void);
    Terms terms; Convergents conv; Value value; Reduce reduce;
#define LOAD(var, name) load((void *)&(var), dll, name, sizeof(var))
    LOAD(open_xll, "xlAutoOpen"); LOAD(close_xll, "xlAutoClose");
    LOAD(terms, "xll_cf_terms"); LOAD(conv, "xll_convergents"); LOAD(value, "xll_cf_value"); LOAD(reduce, "xll_lll_reduce");
#undef LOAD
    if (open_xll == NULL || close_xll == NULL || terms == NULL || conv == NULL || value == NULL || reduce == NULL) { return 2; }
    check(open_xll() == 1);
    for (size_t i = 0; i < 4; ++i) { check(registrations[i] == 1); }
    int64_t a[4] = {1, 2, 3, 4}; int64_t p[4]; int64_t q[4]; size_t n = 0; int32_t complete = 0;
    check(rm_expmath_cf_terms(1.5, a, 4, &n, &complete, NULL) == 0);
    double expected[16] = {(double)n, (double)complete};
    for (size_t i = 0; i < n && i < 4; ++i) { expected[i + 2] = (double)a[i]; }
    row_equal(terms(1.5, 4), expected, n + 2); error_equal(terms(NAN, 4)); error_equal(terms(1, 0));
    XLOPER12 cells[4] = {0}; XLOPER12 range = {0};
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = (double)(i + 1); a[i] = (int64_t)(i + 1); }
    range.xltype = xltypeMulti; range.val.array.lparray = cells; range.val.array.rows = 2; range.val.array.columns = 2;
    double out = 0;
    check(rm_expmath_cf_value(a, 4, &out, NULL) == 0);
    const XLOPER12 *v = value(&range); check(v->xltype == xltypeNum && bits(out) == bits(v->val.num));
    check(rm_expmath_convergents(a, 4, p, 4, q, 4, NULL) == 0);
    for (size_t i = 0; i < 4; ++i) { expected[i] = (double)p[i]; expected[i + 4] = (double)q[i]; }
    row_equal(conv(&range, 4, 4), expected, 8); error_equal(conv(&range, 3, 4));
    cells[1].val.num = 0; error_equal(value(&range)); cells[1].val.num = 2;
    uint32_t swaps = 0;
    check(rm_expmath_lll_reduce(a, 4, 2, &swaps, NULL) == 0); expected[0] = (double)swaps;
    for (size_t i = 0; i < 4; ++i) { expected[i + 1] = (double)a[i]; }
    row_equal(reduce(&range, 2), expected, 5); error_equal(reduce(&range, 0));
    cells[0].val.num = 1.5; error_equal(value(&range));
    error_equal(terms(1, 1.5)); error_equal(reduce(&range, 9));
    range.val.array.rows = -1; error_equal(value(&range)); range.val.array.rows = 2;
    XLOPER12 overflow[4] = {0};
    memcpy(overflow, cells, sizeof overflow); range.val.array.lparray = overflow;
    overflow[0].val.num = 0; overflow[1].val.num = 0x1p62; overflow[2].val.num = 0x1p62; overflow[3].val.num = 0x1p62;
    error_equal(conv(&range, 4, 4));
    check(coerces > 0 && frees >= coerces + 1); check(close_xll() == 1);
    (void)printf("XLL: 4 registrations and UDF comparisons, %u failures\n", failures);
    (void)FreeLibrary(dll); return failures == 0 ? 0 : 1; // NOLINT(misc-include-cleaner): MinGW umbrella headers provide these declarations.
}
