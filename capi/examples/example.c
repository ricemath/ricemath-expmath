#include "ricemath_expmath.h"
#include <stdio.h>
#include <stdint.h>
#include <inttypes.h>

int main(void)
{
    double pi = 0;
    double hi = 0;
    double lo = 0;
    float pi32 = 0;
    int64_t terms[8] = {0};
    int64_t coeffs[3] = {0};
    int64_t p = 0;
    uint32_t q = 0;
    uint64_t x = 0;
    uint64_t y = 0;
    size_t n = 0;
    size_t i;
    int32_t complete = 0;
    int32_t code;
    rm_expmath_error_detail detail;
    if (rm_expmath_constant(RM_EXPMATH_CONSTANT_PI, &pi, NULL) != 0) { return 1; }
    (void)printf("pi: %.17g\n", pi);
    if (rm_expmath_constant_dd(RM_EXPMATH_CONSTANT_PI, &hi, &lo, NULL) != 0) { return 1; }
    (void)printf("pi dd: %.17g %.17g\n", hi, lo);
    if (rm_expmath_cf_terms(pi, terms, 8, &n, &complete, NULL) != 0) { return 1; }
    (void)printf("cf: %zu %" PRId32, n, complete);
    for (i = 0; i < n; ++i) { (void)printf(" %" PRId64, terms[i]); }
    (void)printf("\n");
    if (rm_expmath_best_rational(pi, 113, &p, &q, NULL) != 0) { return 1; }
    (void)printf("rational: %" PRId64 "/%" PRIu32 "\n", p, q);
    if (rm_expmath_pell(61, &x, &y, NULL) != 0) { return 1; }
    (void)printf("pell: %" PRIu64 " %" PRIu64 "\n", x, y);
    if (rm_expmath_find_poly(1.4142135623730951, 100, 1000, coeffs, 3, NULL) != 0) { return 1; }
    (void)printf("poly: %" PRId64 " %" PRId64 " %" PRId64 "\n", coeffs[0], coeffs[1], coeffs[2]);
    if (rm_expmath_constant_f32(RM_EXPMATH_CONSTANT_PI, &pi32, NULL) != 0) { return 1; }
    (void)printf("pi f32: %.9g\n", (double)pi32);
    code = rm_expmath_pell(4, &x, &y, &detail);
    (void)printf("error: %" PRId32 " %" PRId32 " %s %" PRId32 " %s: %s\n",
                 code, rm_expmath_error_kind(code), rm_expmath_error_kind_name(code),
                 code / 256 - 1, detail.field, detail.reason);
    return 0;
}
