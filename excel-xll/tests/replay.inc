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
/* Fewest input slots of each function; a function of plain numbers takes exactly that many. */
static const unsigned char fewest[UDFS] = {2, 1, 1, 1, 1, 2, 2, 3, 3, 2, 1, 1, 1, 2, 4, 3, 2, 1, 4, 1, 2, 3, 3, 3, 4, 2, 2};
/* Rows with an integer above 2^53 are skipped; this is the exact count in the results file. */
enum { EXPECTED_LARGE = 40, EXPECTED_UNFIT = 2 }; /* the two rows with an empty list cannot be a range */

typedef struct { double v; XLOPER12 *x; } Arg;
typedef struct { unsigned lines, done, absent, single, large, unfit, differences; } Counts;
static XLOPER12 heads[2];
static XLOPER12 cellpool[MAXSLOT];
static size_t used;
static Arg plain(double v) { Arg a = {v, NULL}; return a; }
static Arg range(const double *p, size_t n, size_t which) {
    XLOPER12 *h = &heads[which]; size_t m = n < MAXSLOT - used ? n : MAXSLOT - used;
    for (size_t i = 0; i < m; ++i) { cellpool[used + i].xltype = xltypeNum; cellpool[used + i].val.num = p[i]; }
    h->xltype = xltypeMulti; h->val.array.lparray = cellpool + used;
    h->val.array.rows = 1; h->val.array.columns = (int32_t)m; used += m;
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
static int is_plain(size_t f) { return f == 0 || f == 14 || f >= 16; }
/* Arguments of the UDF from the slots of the results file; 0 when the slots do not fit. */
static int arguments(size_t f, const double *s, size_t ns, Arg *a) {
    used = 0;
    size_t bl = ns > 1 && s[1] >= 0 && s[1] < MAXSLOT ? (size_t)s[1] : MAXSLOT;
    size_t need = fewest[f] + (f == 7 || f == 9 ? bl : 0);
    if (ns < need || (is_plain(f) && ns != fewest[f])) { return 0; }
    size_t k = ns - fewest[f];
    if (is_plain(f)) { for (size_t i = 0; i < ns; ++i) { a[i] = plain(s[i]); } return 1; }
    switch (f) {
    case 1: a[0] = range(s, ns, 0); a[1] = plain((double)ns); a[2] = a[1]; return 1;
    case 2: case 10: case 11: case 12: a[0] = range(s, ns, 0); return 1;
    case 3: case 4: a[0] = range(s + 1, k, 0); a[1] = plain(s[0]); return 1;
    case 5: case 6: a[0] = range(s + 2, k, 0); a[1] = plain(s[0]); a[2] = plain(s[1]); return 1;
    case 7: a[0] = range(s + 3, k - bl, 0); a[1] = plain(s[0]); a[2] = range(s + ns - bl, bl, 1); a[3] = plain(s[2]); return 1;
    case 8: a[0] = range(s + 3, k, 0); a[1] = plain(s[0]); a[2] = plain(s[1]); a[3] = plain(s[2]); return 1;
    case 9: a[0] = range(s + 2, bl, 0); a[1] = range(s + 2 + bl, k - bl, 1); a[2] = plain(s[0]); return 1;
    case 13: a[0] = range(s + 2, k, 0); a[1] = plain(s[0]); a[2] = plain(s[1]); a[3] = plain((double)k); return 1;
    case 15: a[0] = plain(s[0]); a[1] = range(s + 3, k, 0); a[2] = plain(s[1]); a[3] = plain(s[2]); a[4] = plain((double)k + 1); return 1;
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
static int expected_error(int32_t status, const XLOPER12 *r) {
    int32_t kind = rm_expmath_error_kind(status);
    int32_t want = xlerrValue;
    if (kind == RM_EXPMATH_INVALID_INPUT || kind == RM_EXPMATH_NO_VALUE) { want = xlerrNum; }
    return r->xltype == xltypeErr && r->val.err == want;
}
static int matches(const XLOPER12 *r, int32_t status, const double *e, size_t ne) {
    if (r == NULL) { return 0; }
    if (status != 0) { return expected_error(status, r); }
    if (r->xltype == xltypeNum) { return ne == 1 && bits(r->val.num) == bits(e[0]); }
    if (r->xltype != xltypeMulti || r->val.array.rows != 1 || (size_t)r->val.array.columns > ne) { return 0; }
    /* A list may be shorter than the output slots of the file: the unused slots must be zero. */
    size_t cols = (size_t)r->val.array.columns;
    for (size_t i = 0; i < cols; ++i) {
        if (r->val.array.lparray[i].xltype != xltypeNum || bits(r->val.array.lparray[i].val.num) != bits(e[i])) { return 0; }
    }
    for (size_t i = cols; i < ne; ++i) { if (bits(e[i]) != 0) { return 0; } }
    return 1;
}
static char *next_field(char **cursor) {
    char *s = *cursor; char *t = s == NULL ? NULL : strchr(s, '\t');
    *cursor = t == NULL ? NULL : t + 1;
    if (t != NULL) { *t = '\0'; }
    return s;
}
/* One R line (after the tab): count it, call the UDF, compare. */
static void one_line(char *cursor, const FARPROC *procs, Counts *c) {
    static double in[MAXSLOT]; static double out[MAXSLOT]; static Arg args[5];
    const char *precision = next_field(&cursor); const char *number = next_field(&cursor);
    const char *label = next_field(&cursor); const char *input = next_field(&cursor); const char *output = next_field(&cursor);
    const char *status = next_field(&cursor);
    size_t f = number == NULL ? UDFS : (size_t)strtoul(number, NULL, 10);
    int big = 0; int ignored = 0;
    ++c->lines;
    if (status == NULL || f >= UDFS) { ++c->unfit; return; }
    if (strcmp(precision, "f64") != 0) { ++c->single; return; }
    if (procs[f] == NULL) { ++c->absent; return; }
    size_t ns = parse(input, udfs[f].in, in, &big); size_t ne = parse(output, udfs[f].out, out, &ignored);
    if (ns == SIZE_MAX || ne == SIZE_MAX || !arguments(f, in, ns, args)) { ++c->unfit; (void)printf("replay unfit: %s %s\n", udfs[f].name, label); return; }
    if (big) { ++c->large; return; }
    const XLOPER12 *r = dispatch(&udfs[f], procs[f], args);
    ++c->done;
    if (!matches(r, (int32_t)strtol(status, NULL, 10), out, ne) && c->differences++ < 10) {
        (void)printf("replay difference: %s %s status %s\n", udfs[f].name, label, status);
    }
}
static void replay(HMODULE dll, const char *path) {
    static char line[1 << 22];
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)printf("results file missing: %s\n", path); check(0); return; }
    FARPROC procs[UDFS] = {0}; Counts c = {0}; long end = -1;
    for (size_t i = 0; i < UDFS; ++i) { char name[64]; (void)snprintf(name, sizeof name, "xll_%s", udfs[i].name); procs[i] = GetProcAddress(dll, name); }
    while (fgets(line, sizeof line, file) != NULL) {
        size_t len = strlen(line);
        if (len > 0 && line[len - 1] == '\n') { line[len - 1] = '\0'; }
        if (strncmp(line, "END ", 4) == 0) { end = strtol(line + 4, NULL, 10); }
        if (strncmp(line, "R\t", 2) == 0) { one_line(line + 2, procs, &c); }
    }
    (void)fclose(file);
    (void)printf("XLL replay: %u lines, %u replayed, %u not registered, %u f32, %u large integers, %u unfit, %u differences\n",
                 c.lines, c.done, c.absent, c.single, c.large, c.unfit, c.differences);
    check(end == (long)c.lines && c.differences == 0 && c.done > 0 && c.large == EXPECTED_LARGE && c.unfit == EXPECTED_UNFIT);
}
