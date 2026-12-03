#include "ricemath_expmath.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks = 0;
static int failed = 0;

static void check(int passed, const char *name)
{
    ++checks;
    if (!passed) {
        (void)printf("FAIL: %s\n", name);
        failed = 1;
    }
}
#define CHECK(expr) check((expr), #expr)
#define CODE(expr, expected) CHECK((expr) == (expected))

/* Both float interfaces exercise the same calls with distinct typed storage. */
#define FLOAT_CHECKS(suffix, type, pi_value) \
static void check_float##suffix(void) \
{ \
    type series_out[2] = {0}; \
    const type exp_series[2] = {0, 1}; \
    type value = 0; \
    const type series[2] = {1, 1}; \
    const type relation[2] = {3, 4}; \
    const type basis[1] = {pi_value}; \
    type num[1] = {0}; \
    type den[2] = {0}; \
    type work[2] = {0}; \
    const int64_t negative[2] = {-3, 4}; \
    int64_t terms[8] = {0}; \
    int64_t p = 0; \
    int64_t rel[2] = {0}; \
    uint32_t q = 0; \
    uint32_t iterations = 0; \
    size_t n = 0; \
    int32_t complete = 0; \
    CODE(rm_expmath_constant##suffix(RM_EXPMATH_CONSTANT_PI, &value, NULL), 0); \
    CHECK(value == (pi_value)); \
    CODE(rm_expmath_cf_terms##suffix(pi_value, terms, 8, &n, &complete, NULL), 0); \
    CODE(rm_expmath_cf_value##suffix(negative, 2, &value, NULL), 0); \
    CHECK(value == (type)-2.75); \
    CODE(rm_expmath_best_rational##suffix(pi_value, 113, &p, &q, NULL), 0); \
    CHECK(p == 355 && q == 113); \
    CODE(rm_expmath_rational_within##suffix((type)0.375, (type)0.125, &p, &q, NULL), 0); \
    CHECK(p == 1 && q == 2); \
    CODE(rm_expmath_pade##suffix(series, 2, num, 1, den, 2, work, 2, NULL), 0); \
    CHECK(num[0] == 1 && den[0] == 1 && den[1] == -1); \
    CODE(rm_expmath_pade_eval##suffix(num, 1, den, 2, (type)0.5, &value, NULL), 0); \
    CHECK(value == 2); \
    CODE(rm_expmath_series_reciprocal##suffix(series, 2, series_out, 2, NULL), 0); \
    CHECK(series_out[0] == 1 && series_out[1] == -1); \
    CODE(rm_expmath_series_exp##suffix(exp_series, 2, series_out, 2, NULL), 0); \
    CHECK(series_out[0] == 1 && series_out[1] == 1); \
    CODE(rm_expmath_series_log##suffix(series, 2, series_out, 2, NULL), 0); \
    CHECK(series_out[0] == 0 && series_out[1] == 1); \
    CODE(rm_expmath_pslq##suffix(relation, 2, 100, 200, rel, 2, &iterations, NULL), 0); \
    CHECK(rel[0] == 4 && rel[1] == -3); \
    CODE(rm_expmath_find_poly##suffix((type)0.75, 100, 1000, rel, 2, NULL), 0); \
    CHECK(rel[0] == -3 && rel[1] == 4); \
    CODE(rm_expmath_identify_linear##suffix(pi_value, basis, 1, 100, 1000, rel, 2, NULL), 0); \
    CHECK(rel[0] == 1 && rel[1] == -1); \
}
FLOAT_CHECKS(, double, 3.141592653589793)
FLOAT_CHECKS(_f32, float, 3.1415927f)

static void check_integer_and_double(void)
{
    double hi = 0;
    double lo = 0;
    const int64_t expected[8] = {3, 7, 15, 1, 292, 1, 1, 1};
    const int64_t input[4] = {3, 7, 15, 1};
    int64_t terms[8] = {0};
    int64_t p[4] = {0};
    int64_t q[4] = {0};
    int64_t basis[4] = {1, 0, 5, 1};
    uint64_t period[4] = {0};
    uint64_t a0 = 0;
    uint64_t x = 0;
    uint64_t y = 0;
    uint32_t swaps = 99;
    size_t n = 0;
    int32_t complete = 1;
    CODE(rm_expmath_constant_dd(RM_EXPMATH_CONSTANT_PI, &hi, &lo, NULL), 0);
    CHECK(hi == 3.141592653589793);
    CHECK(lo == 1.2246467991473532e-16);
    CODE(rm_expmath_cf_terms(3.141592653589793, terms, 8, &n, &complete, NULL), 0);
    CHECK(n == 8 && complete == 0);
    CHECK(memcmp(terms, expected, sizeof expected) == 0);
    CODE(rm_expmath_convergents(input, 4, p, 4, q, 4, NULL), 0);
    CHECK(p[3] == 355 && q[3] == 113);
    CODE(rm_expmath_sqrt_cf(3, period, 4, &a0, &n, NULL), 0);
    CHECK(a0 == 1 && n == 2 && period[0] == 1 && period[1] == 2);
    CODE(rm_expmath_pell(3, &x, &y, NULL), 0);
    CHECK(x == 2 && y == 1);
    CODE(rm_expmath_lll_reduce(basis, 4, 2, &swaps, NULL), 0);
    CHECK(swaps == 0);
    CHECK(basis[0] == 1 && basis[1] == 0 && basis[2] == 0 && basis[3] == 1);
}

static void check_errors(void)
{
    uint64_t x = 123;
    uint64_t y = 456;
    double value = 789;
    const double num[1] = {1};
    const double den[2] = {1, -1};
    const int64_t terms[1] = {3};
    CODE(rm_expmath_pell(4, &x, &y, NULL), 257);
    CHECK(x == 123 && y == 456);
    CODE(rm_expmath_pade_eval(num, 1, den, 2, 1, &value, NULL), 2);
    CHECK(value == 789);
    CODE(rm_expmath_constant(12, &value, NULL), 257);
    CODE(rm_expmath_cf_value(terms, 0, &value, NULL), 257);
}

static void check_null_continued_fractions(void)
{
    double value = 0;
    double lo = 0;
    int64_t terms[2] = {3, 4};
    int64_t p[2] = {0};
    int64_t q[2] = {0};
    size_t n = 0;
    int32_t complete = 0;
    CODE(rm_expmath_constant(0, NULL, NULL), 515);
    CODE(rm_expmath_constant_dd(0, NULL, &lo, NULL), 515);
    CODE(rm_expmath_constant_dd(0, &value, NULL, NULL), 771);
    CODE(rm_expmath_cf_terms(0.5, NULL, 2, &n, &complete, NULL), 515);
    CODE(rm_expmath_cf_terms(0.5, terms, 2, NULL, &complete, NULL), 1027);
    CODE(rm_expmath_cf_terms(0.5, terms, 2, &n, NULL, NULL), 1283);
    CODE(rm_expmath_convergents(NULL, 2, p, 2, q, 2, NULL), 259);
    CODE(rm_expmath_convergents(terms, 2, NULL, 2, q, 2, NULL), 771);
    CODE(rm_expmath_convergents(terms, 2, p, 2, NULL, 2, NULL), 1283);
    CODE(rm_expmath_cf_value(NULL, 2, &value, NULL), 259);
    CODE(rm_expmath_cf_value(NULL, 0, &value, NULL), 259);
    CODE(rm_expmath_cf_value(terms, 2, NULL, NULL), 771);
}

static void check_null_rational_and_quadratic(void)
{
    int64_t p = 0;
    uint32_t q = 0;
    uint64_t terms[4] = {0};
    uint64_t a0 = 0;
    uint64_t x = 0;
    uint64_t y = 0;
    size_t period = 0;
    CODE(rm_expmath_best_rational(0.5, 113, NULL, &q, NULL), 771);
    CODE(rm_expmath_best_rational(0.5, 113, &p, NULL, NULL), 1027);
    CODE(rm_expmath_rational_within(0.375, 0.125, NULL, &q, NULL), 771);
    CODE(rm_expmath_rational_within(0.375, 0.125, &p, NULL, NULL), 1027);
    CODE(rm_expmath_sqrt_cf(3, NULL, 4, &a0, &period, NULL), 515);
    CODE(rm_expmath_sqrt_cf(3, terms, 4, NULL, &period, NULL), 1027);
    CODE(rm_expmath_sqrt_cf(3, terms, 4, &a0, NULL, NULL), 1283);
    CODE(rm_expmath_pell(3, NULL, &y, NULL), 515);
    CODE(rm_expmath_pell(3, &x, NULL, NULL), 771);
}

static void check_null_pade(void)
{
    const double c[2] = {1, 1};
    double num[1] = {1};
    double den[2] = {1, -1};
    double work[2] = {0};
    double value = 0;
    CODE(rm_expmath_pade(NULL, 2, num, 1, den, 2, work, 2, NULL), 259);
    CODE(rm_expmath_pade(c, 2, NULL, 1, den, 2, work, 2, NULL), 771);
    CODE(rm_expmath_pade(c, 2, num, 1, NULL, 2, work, 2, NULL), 1283);
    CODE(rm_expmath_pade(c, 2, num, 1, den, 2, NULL, 2, NULL), 1795);
    CODE(rm_expmath_pade_eval(NULL, 1, den, 2, 0.5, &value, NULL), 259);
    CODE(rm_expmath_pade_eval(num, 1, NULL, 2, 0.5, &value, NULL), 771);
    CODE(rm_expmath_pade_eval(num, 1, den, 2, 0.5, NULL, NULL), 1539);
}

static void check_null_relations(void)
{
    const double input[2] = {3, 4};
    const double basis[1] = {3.141592653589793};
    int64_t rel[2] = {0};
    int64_t lattice[4] = {1, 0, 5, 1};
    uint32_t count = 0;
    CODE(rm_expmath_pslq(NULL, 2, 100, 200, rel, 2, &count, NULL), 259);
    CODE(rm_expmath_pslq(input, 2, 100, 200, NULL, 2, &count, NULL), 1283);
    CODE(rm_expmath_pslq(input, 2, 100, 200, rel, 2, NULL, NULL), 1795);
    CODE(rm_expmath_lll_reduce(NULL, 4, 2, &count, NULL), 259);
    CODE(rm_expmath_lll_reduce(lattice, 4, 2, NULL, NULL), 1027);
    CODE(rm_expmath_find_poly(0.75, 100, 1000, NULL, 2, NULL), 1027);
    CODE(rm_expmath_identify_linear(3.141592653589793, NULL, 1, 100, 1000, rel, 2, NULL), 515);
    CODE(rm_expmath_identify_linear(3.141592653589793, basis, 1, 100, 1000, NULL, 2, NULL), 1539);
}

static void check_metadata(void)
{
    const char *const names[6] = {
        "ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"
    };
    int32_t kind;
    CHECK(rm_expmath_error_kind(515) == 3);
    CHECK(strcmp(rm_expmath_error_kind_name(rm_expmath_error_kind(515)), "null_pointer") == 0);
    for (kind = 0; kind < 6; ++kind) {
        CHECK(strcmp(rm_expmath_error_kind_name(kind), names[kind]) == 0);
    }
    CHECK(strcmp(rm_expmath_error_kind_name(99), "unknown") == 0);
    CHECK(rm_expmath_version()[0] != '\0');
}

static void check_detail(void)
{
    rm_expmath_error_detail d;
    const rm_expmath_error_detail zero = {0};
    uint64_t x = 0;
    uint64_t y = 0;
    CHECK(sizeof d == 208);
    CHECK(offsetof(rm_expmath_error_detail, code) == 0);
    CHECK(offsetof(rm_expmath_error_detail, set) == 4);
    CHECK(offsetof(rm_expmath_error_detail, expected) == 8);
    CHECK(offsetof(rm_expmath_error_detail, found) == 16);
    CHECK(offsetof(rm_expmath_error_detail, index) == 24);
    CHECK(offsetof(rm_expmath_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_expmath_error_detail, found_value) == 40);
    CHECK(offsetof(rm_expmath_error_detail, field) == 48);
    CHECK(offsetof(rm_expmath_error_detail, reason) == 80);
    (void)memset(&d, 0x5a, sizeof d);
    CODE(rm_expmath_pell(4, &x, &y, &d), 257);
    CHECK(d.code == 257 && d.set == 0);
    CHECK(strcmp(d.field, "n") == 0);
    CHECK(strcmp(d.reason, "must not be a perfect square") == 0);
    (void)memset(&d, 0x5a, sizeof d);
    CODE(rm_expmath_pell(3, NULL, &y, &d), 515);
    CHECK(d.code == 515 && d.set == 0);
    CHECK(strcmp(d.field, "out_x") == 0);
    (void)memset(&d, 0x5a, sizeof d);
    CODE(rm_expmath_pell(3, &x, &y, &d), 0);
    CHECK(memcmp((const unsigned char *)&d, (const unsigned char *)&zero, sizeof d) == 0);
}

static void check_matrix(void)
{
    int64_t a[1] = {2};
    int64_t out[1] = {0};
    const int64_t b[1] = {4};
    size_t rank = 0;
    CODE(rm_expmath_hermite_normal_form(a, 1, 1, &rank, NULL), 0);
    CODE(rm_expmath_hermite_normal_form_f32(a, 1, 1, &rank, NULL), 0);
    CHECK(rank == 1 && a[0] == 2);
    CODE(rm_expmath_smith_normal_form(a, 1, 1, out, 1, &rank, NULL), 0);
    CODE(rm_expmath_smith_normal_form_f32(a, 1, 1, out, 1, &rank, NULL), 0);
    CHECK(rank == 1 && out[0] == 2);
    CODE(rm_expmath_integer_kernel(a, 1, 1, out, 1, &rank, NULL), 0);
    CODE(rm_expmath_integer_kernel_f32(a, 1, 1, out, 1, &rank, NULL), 0);
    CHECK(rank == 0 && out[0] == 0);
    CODE(rm_expmath_solve_integer(a, 1, 1, b, 1, out, 1, NULL), 0);
    CODE(rm_expmath_solve_integer_f32(a, 1, 1, b, 1, out, 1, NULL), 0);
    CHECK(out[0] == 2);
}

static void check_part2(void)
{
    int64_t terms[4] = {0};
    int64_t left = 0;
    int64_t right = 0;
    uint32_t ld = 0;
    uint32_t rd = 0;
    uint64_t x = 0;
    uint64_t y = 0;
    uint64_t pairs[4] = {0};
    size_t k = 0;
    size_t period = 0;
    CODE(rm_expmath_quadratic_cf(0, 1, 2, terms, 4, &k, &period, NULL), 0);
    CHECK(k == 1 && period == 1 && terms[0] == 1 && terms[1] == 2);
    CODE(rm_expmath_pell_negative(2, &x, &y, NULL), 0);
    CHECK(x == 1 && y == 1);
    CODE(rm_expmath_pell_nth(2, 2, &x, &y, NULL), 0);
    CHECK(x == 17 && y == 12);
    CODE(rm_expmath_pell_general(13, -3, pairs, 2, &k, NULL), 0);
    CHECK(k == 2 && pairs[0] == 7 && pairs[1] == 2 && pairs[2] == 137 && pairs[3] == 38);
    CODE(rm_expmath_pell_general_next(2, 1, 1, &x, &y, NULL), 0);
    CHECK(x == 7 && y == 5);
    CODE(rm_expmath_farey_neighbors(2, 5, 10, &left, &ld, &right, &rd, NULL), 0);
    CHECK(left == 3 && ld == 8 && right == 3 && rd == 7);
    CODE(rm_expmath_simplest_between(1, 3, 1, 2, &left, &ld, NULL), 0);
    CHECK(left == 2 && ld == 5);
    CODE(rm_expmath_quadratic_cf_f32(0, 1, 2, terms, 4, &k, &period, NULL), 0);
    CHECK(k == 1 && period == 1 && terms[0] == 1 && terms[1] == 2);
    CODE(rm_expmath_pell_negative_f32(2, &x, &y, NULL), 0);
    CHECK(x == 1 && y == 1);
    CODE(rm_expmath_pell_nth_f32(2, 2, &x, &y, NULL), 0);
    CHECK(x == 17 && y == 12);
    CODE(rm_expmath_pell_general_f32(13, -3, pairs, 2, &k, NULL), 0);
    CHECK(k == 2 && pairs[0] == 7 && pairs[1] == 2 && pairs[2] == 137 && pairs[3] == 38);
    CODE(rm_expmath_pell_general_next_f32(2, 1, 1, &x, &y, NULL), 0);
    CHECK(x == 7 && y == 5);
    CODE(rm_expmath_farey_neighbors_f32(2, 5, 10, &left, &ld, &right, &rd, NULL), 0);
    CHECK(left == 3 && ld == 8 && right == 3 && rd == 7);
    CODE(rm_expmath_simplest_between_f32(1, 3, 1, 2, &left, &ld, NULL), 0);
    CHECK(left == 2 && ld == 5);
}

int main(void)
{
    check_float();
    check_float_f32();
    check_integer_and_double();
    check_errors();
    check_null_continued_fractions();
    check_null_rational_and_quadratic();
    check_null_pade();
    check_null_relations();
    check_metadata();
    check_detail();
    check_matrix();
    check_part2();
    (void)printf("%u checks\n", checks);
    return failed;
}
