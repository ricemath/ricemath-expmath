/* Executable documentation checks, included by harness.c so the gate links them. */
static const char *const documented_ids[] = {
#define UDF(fn, id, shape, help) "| `EXPMATH." #id "` |",
#include "udf_list.h"
#undef UDF
};
enum { DOC_IDS = sizeof documented_ids / sizeof documented_ids[0], DOC_EXAMPLES = 4 };

/* Render numbers with twelve significant digits, including trailing zeros. */
static void doc_result(char *line, size_t room, const char *formula, const XLOPER12 *v) {
    int n = snprintf(line, room, "%s | ", formula);
    if (n < 0 || (size_t)n >= room || v == NULL) { check(0); return; }
    size_t at = (size_t)n;
    if (v->xltype == xltypeErr) {
        check(v->val.err == xlerrNum);
        (void)snprintf(line + at, room - at, "%s", v->val.err == xlerrNum ? "#NUM!" : "#VALUE!");
        return;
    }
    if (v->xltype == xltypeNum) {
        (void)snprintf(line + at, room - at, "%#.12g", v->val.num); return;
    }
    check(v->xltype == xltypeMulti && v->val.array.rows == 1);
    if (v->xltype != xltypeMulti || v->val.array.rows != 1) { return; }
    for (int32_t i = 0; i < v->val.array.columns; ++i) {
        const XLOPER12 *cell = &v->val.array.lparray[i];
        check(cell->xltype == xltypeNum);
        n = snprintf(line + at, room - at, "%s%#.12g", i == 0 ? "" : ", ", cell->val.num);
        if (n < 0 || (size_t)n >= room - at) { check(0); return; }
        at += (size_t)n;
    }
}
static void doc_examples(HMODULE dll, char lines[DOC_EXAMPLES][256]) {
    Arg a[5] = {0}; const double terms[] = {1, 2, 2};
    used = 0; a[0] = range(terms, 3, 0);
    doc_result(lines[0], 256, "=EXPMATH.CF_VALUE({1,2,2})", udf(dll, 2, a));
    a[0] = plain(2);
    doc_result(lines[1], 256, "=EXPMATH.PELL(2)", udf(dll, 17, a));
    const double num[] = {1, 0.5}; const double den[] = {1, -0.5};
    used = 0; a[0] = range(num, 2, 0); a[1] = range(den, 2, 1); a[2] = plain(0.5);
    doc_result(lines[2], 256, "=EXPMATH.PADE_EVAL({1,0.5},{1,-0.5},0.5)", udf(dll, 9, a));
    a[0] = plain(4);
    doc_result(lines[3], 256, "=EXPMATH.PELL(4)", udf(dll, 17, a));
    for (size_t i = 0; i < DOC_EXAMPLES; ++i) { (void)puts(lines[i]); }
}
/* Stop at the first changed, missing or extra line of the marked block. */
static void doc_compare(FILE *doc, const char *expected, size_t number) {
    char actual[512] = "<end of file>";
    if (fgets(actual, sizeof actual, doc) != NULL) { actual[strcspn(actual, "\r\n")] = '\0'; }
    if (strcmp(actual, expected) != 0) {
        (void)printf("XLL document example line %lu differs:\n  document: %s\n  harness:  %s\n", (unsigned long)number, actual, expected);
        check(0);
    }
}
static void check_docs(HMODULE dll) {
    unsigned before_docs = failures;
    char examples[DOC_EXAMPLES][256] = {{0}};
    doc_examples(dll, examples);
    FILE *doc = fopen("docs/excel-xll.md", "r");
    if (doc == NULL) { (void)puts("XLL document missing: docs/excel-xll.md"); check(0); return; }
    unsigned found[DOC_IDS] = {0}; char line[2048]; int marked = 0;
    while (fgets(line, sizeof line, doc) != NULL) {
        for (size_t i = 0; i < DOC_IDS; ++i) { if (strstr(line, documented_ids[i]) != NULL) { ++found[i]; } }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->\n") == 0) { marked = 1; break; }
    }
    for (size_t i = 0; i < DOC_IDS; ++i) {
        if (found[i] != 1) { (void)printf("XLL document needs exactly one function row: %s\n", documented_ids[i]); check(0); }
    }
    if (marked == 0) { (void)puts("XLL document example marker missing"); check(0); }
    else {
        unsigned before = failures;
        doc_compare(doc, "```text", 0);
        for (size_t i = 0; i < DOC_EXAMPLES && failures == before; ++i) { doc_compare(doc, examples[i], i + 1); }
        if (failures == before) { doc_compare(doc, "```", DOC_EXAMPLES + 1); }
    }
    (void)fclose(doc);
    if (failures == before_docs) { (void)puts("XLL document: function table and example match"); }
}
