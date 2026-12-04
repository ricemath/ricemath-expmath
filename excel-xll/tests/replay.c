/* Replay of the results file through the UDFs of the XLL. Included by harness.c.
 * R line: R, precision, function number, label, input slots, output slots, status, field.
 * A slot is 16 hex digits of the bits of a double; a "-" field is none. The kinds of the slots:
 * f float, n plain number, i signed integer bits, u unsigned integer bits (the last kind repeats). */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

typedef struct { const char *name, *shape, *in, *out; } Udf;
/* Index = function number of the results file; one row for every C export in scope. */
static const Udf udfs[] = {
    {"cf_terms", "BB", "fn", "nni"}, {"convergents", "QBB", "i", "i"}, {"cf_value", "Q", "i", "f"},
    {"lll_reduce", "QB", "ni", "ni"}, {"hermite_normal_form", "QB", "ni", "ni"},
    {"smith_normal_form", "QBB", "nni", "ni"}, {"integer_kernel", "QBB", "nni", "ni"},
    {"solve_integer", "QBQB", "nnni", "i"}, {"pade", "QBBB", "nnnf", "f"}, {"pade_eval", "QQB", "fnf", "f"},
    {"series_reciprocal", "Q", "f", "f"}, {"series_exp", "Q", "f", "f"}, {"series_log", "Q", "f", "f"},
    {"pslq", "QBBB", "inf", "ni"}, {"find_poly", "BBBB", "finn", "i"}, {"identify_linear", "BQBBB", "finf", "i"},
    {"sqrt_cf", "BB", "un", "unu"}, {"pell", "B", "u", "u"}, {"quadratic_cf", "BBBB", "iiun", "nni"},
    {"pell_negative", "B", "u", "u"}, {"pell_nth", "BB", "un", "u"}, {"pell_general", "BBB", "uin", "nu"},
    {"pell_general_next", "BBB", "uuu", "u"}, {"farey_neighbors", "BBB", "inn", "inin"},
    {"simplest_between", "BBBB", "inin", "in"}, {"best_rational", "BB", "fn", "in"},
    {"rational_within", "BB", "ff", "in"},
};
enum { UDFS = sizeof udfs / sizeof udfs[0], MAXSLOT = 16400 };
/* Rows with an integer above 2^53 are skipped; this is the exact count in the results file. */
enum { EXPECTED_LARGE = 0 };

typedef struct { double v; XLOPER12 *x; } Arg;
static XLOPER12 heads[2];
static XLOPER12 cellpool[MAXSLOT];
static size_t used;
static Arg plain(double v) { Arg a = {v, NULL}; return a; }
static Arg range(const double *p, size_t n, size_t which) {
    XLOPER12 *h = &heads[which];
    for (size_t i = 0; i < n && used + i < MAXSLOT; ++i) { cellpool[used + i].xltype = xltypeNum; cellpool[used + i].val.num = p[i]; }
    h->xltype = xltypeMulti; h->val.array.lparray = &cellpool[used];
    h->val.array.rows = 1; h->val.array.columns = (int32_t)n; used += n;
    Arg a = {0, h}; return a;
}
typedef XLOPER12 *(*FB)(double);
typedef XLOPER12 *(*FBB)(double, double);
typedef XLOPER12 *(*FBBB)(double, double, double);
typedef XLOPER12 *(*FBBBB)(double, double, double, double);
typedef XLOPER12 *(*FQ)(XLOPER12 *);
typedef XLOPER12 *(*FQB)(XLOPER12 *, double);
typedef XLOPER12 *(*FQBB)(XLOPER12 *, double, double);
typedef XLOPER12 *(*FQBBB)(XLOPER12 *, double, double, double);
typedef XLOPER12 *(*FQBQB)(XLOPER12 *, double, XLOPER12 *, double);
typedef XLOPER12 *(*FQQB)(XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(*FBQBBB)(double, XLOPER12 *, double, double, double);
#define V(i) a[i].v
#define X(i) a[i].x
#define CALL(sh, T, ...) if (strcmp(u->shape, sh) == 0) { T fn; memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(__VA_ARGS__); }
static XLOPER12 *dispatch(const Udf *u, FARPROC p, const Arg *a) {
    CALL("B", FB, V(0)) CALL("BB", FBB, V(0), V(1)) CALL("BBB", FBBB, V(0), V(1), V(2))
    CALL("BBBB", FBBBB, V(0), V(1), V(2), V(3)) CALL("Q", FQ, X(0)) CALL("QB", FQB, X(0), V(1))
    CALL("QBB", FQBB, X(0), V(1), V(2)) CALL("QBBB", FQBBB, X(0), V(1), V(2), V(3))
    CALL("QBQB", FQBQB, X(0), V(1), X(2), V(3)) CALL("QQB", FQQB, X(0), X(1), V(2))
    CALL("BQBBB", FBQBBB, V(0), X(1), V(2), V(3), V(4))
    return NULL;
}
/* Arguments of the UDF from the slots of the results file; 0 when the slots do not fit. */
static int arguments(size_t f, const double *s, size_t ns, Arg *a) {
    used = 0;
    size_t k = ns > 3 ? ns - 3 : 0; size_t bl = ns > 1 && s[1] >= 0 && s[1] < MAXSLOT ? (size_t)s[1] : MAXSLOT;
    switch (f) {
    case 0: case 14: case 16: case 20: case 25: case 26: case 21: case 22: case 23: case 24: case 17: case 18: case 19:
        for (size_t i = 0; i < ns && i < 5; ++i) { a[i] = plain(s[i]); }
        return ns == (f == 17 || f == 19 ? 1U : f == 24 || f == 18 || f == 14 ? 4U : f == 0 || f == 16 || f == 20 || f == 25 || f == 26 ? 2U : 3U);
    case 1: a[0] = range(s, ns, 0); a[1] = plain((double)ns); a[2] = a[1]; return ns > 0;
    case 2: case 10: case 11: case 12: a[0] = range(s, ns, 0); return ns > 0;
    case 3: case 4: if (ns < 1) { return 0; } a[0] = range(s + 1, ns - 1, 0); a[1] = plain(s[0]); return 1;
    case 5: case 6: if (ns < 2) { return 0; } a[0] = range(s + 2, ns - 2, 0); a[1] = plain(s[0]); a[2] = plain(s[1]); return 1;
    case 7: if (ns < 3 + bl) { return 0; }
        a[0] = range(s + 3, ns - 3 - bl, 0); a[1] = plain(s[0]); a[2] = range(s + ns - bl, bl, 1); a[3] = plain(s[2]); return 1;
    case 8: if (ns < 3) { return 0; } a[0] = range(s + 3, k, 0); a[1] = plain(s[0]); a[2] = plain(s[1]); a[3] = plain(s[2]); return 1;
    case 9: if (ns < 2 + bl) { return 0; }
        a[0] = range(s + 2, bl, 0); a[1] = range(s + 2 + bl, ns - 2 - bl, 1); a[2] = plain(s[0]); return 1;
    case 13: if (ns < 2) { return 0; } a[0] = range(s + 2, ns - 2, 0); a[1] = plain(s[0]); a[2] = plain(s[1]); a[3] = plain((double)(ns - 2)); return 1;
    case 15: if (ns < 3) { return 0; }
        a[0] = plain(s[0]); a[1] = range(s + 3, k, 0); a[2] = plain(s[1]); a[3] = plain(s[2]); a[4] = plain((double)k + 1); return 1;
    default: return 0;
    }
}
static double decode(uint64_t u, char kind, int *large) {
    double d = 0; int64_t s = 0;
    if (kind == 'i') { memcpy(&s, &u, sizeof s); *large |= s > (INT64_C(1) << 53) || s < -(INT64_C(1) << 53); return (double)s; }
    if (kind == 'u') { *large |= u > (UINT64_C(1) << 53); return (double)u; }
    memcpy(&d, &u, sizeof d); return d;
}
/* Count of slots, or SIZE_MAX when the field is not a list of hex slots. */
static size_t parse(const char *text, const char *kinds, double *v, int *large) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; size_t k = strlen(kinds);
    while (*text != '\0') {
        char *end = NULL; uint64_t u = strtoull(text, &end, 16);
        if (end == text || n >= MAXSLOT || (*end != ',' && *end != '\0')) { return SIZE_MAX; }
        v[n] = decode(u, kinds[n < k ? n : k - 1], large); ++n;
        text = *end == ',' ? end + 1 : end;
    }
    return n;
}
static int matches(const XLOPER12 *r, int32_t status, const double *e, size_t ne) {
    if (r == NULL) { return 0; }
    if (status != 0) {
        int32_t kind = rm_expmath_error_kind(status);
        int32_t want = kind == RM_EXPMATH_INVALID_INPUT || kind == RM_EXPMATH_NO_VALUE ? xlerrNum : xlerrValue;
        return r->xltype == xltypeErr && r->val.err == want;
    }
    if (r->xltype == xltypeNum) { return ne == 1 && bits(r->val.num) == bits(e[0]); }
    if (r->xltype != xltypeMulti || r->val.array.rows != 1 || (size_t)r->val.array.columns != ne) { return 0; }
    for (size_t i = 0; i < ne; ++i) {
        if (r->val.array.lparray[i].xltype != xltypeNum || bits(r->val.array.lparray[i].val.num) != bits(e[i])) { return 0; }
    }
    return 1;
}
static char *next_field(char **cursor) {
    char *s = *cursor; char *t = s == NULL ? NULL : strchr(s, '\t');
    *cursor = t == NULL ? NULL : t + 1;
    if (t != NULL) { *t = '\0'; }
    return s;
}
static void replay(HMODULE dll, const char *path) {
    static char line[1 << 22]; static double in[MAXSLOT]; static double out[MAXSLOT]; static Arg args[5];
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)printf("results file missing: %s\n", path); check(0); return; }
    FARPROC procs[UDFS] = {0};
    for (size_t i = 0; i < UDFS; ++i) { char name[64]; (void)snprintf(name, sizeof name, "xll_%s", udfs[i].name); procs[i] = GetProcAddress(dll, name); }
    unsigned lines = 0; unsigned done = 0; unsigned absent = 0; unsigned single = 0; unsigned large = 0; unsigned unfit = 0; unsigned differences = 0;
    long end = -1;
    while (fgets(line, sizeof line, file) != NULL) {
        size_t len = strlen(line);
        if (len > 0 && line[len - 1] != '\n' && !feof(file)) { ++unfit; check(0); break; }
        if (len > 0 && line[len - 1] == '\n') { line[len - 1] = '\0'; }
        if (strncmp(line, "END ", 4) == 0) { end = strtol(line + 4, NULL, 10); continue; }
        if (line[0] != 'R' || line[1] != '\t') { continue; }
        char *cursor = line + 2; ++lines;
        const char *precision = next_field(&cursor); const char *number = next_field(&cursor);
        const char *label = next_field(&cursor); char *input = next_field(&cursor); char *output = next_field(&cursor);
        const char *status = next_field(&cursor);
        size_t f = number == NULL ? UDFS : (size_t)strtoul(number, NULL, 10);
        if (status == NULL || f >= UDFS) { ++unfit; check(0); continue; }
        if (strcmp(precision, "f64") != 0) { ++single; continue; }
        if (procs[f] == NULL) { ++absent; continue; }
        int big = 0; int ignored = 0;
        size_t ns = parse(input, udfs[f].in, in, &big); size_t ne = parse(output, udfs[f].out, out, &ignored);
        if (ns == SIZE_MAX || ne == SIZE_MAX) { ++unfit; check(0); continue; }
        if (big) { ++large; continue; }
        if (!arguments(f, in, ns, args)) { ++unfit; continue; }
        const XLOPER12 *r = dispatch(&udfs[f], procs[f], args);
        ++done;
        if (!matches(r, (int32_t)strtol(status, NULL, 10), out, ne)) {
            if (differences++ < 10) { (void)printf("replay difference: %s %s status %s\n", udfs[f].name, label, status); }
        }
    }
    (void)fclose(file);
    (void)printf("XLL replay: %u lines, %u replayed, %u not registered, %u f32, %u large integers, %u unfit, %u differences\n",
                 lines, done, absent, single, large, unfit, differences);
    check(end == (long)lines && differences == 0 && done > 0 && large == EXPECTED_LARGE && unfit == 0);
}
