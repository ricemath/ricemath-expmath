#' @useDynLib ricemathexpmath, .registration = TRUE
NULL

# Turn the list of a .Call wrapper into a value, or raise an error of class
# ricemath_error that carries the kind, the field and the reason of the C library.
rm_value <- function(res) {
  if (res$status != 0L) {
    msg <- paste0(res$kind, ": ", res$field, ": ", res$reason)
    stop(structure(
      class = c("ricemath_error", "error", "condition"),
      list(message = msg, call = sys.call(-1), kind = res$kind, field = res$field,
           reason = res$reason, status = res$status)
    ))
  }
  res$value
}

# Convert an R value to a plain double vector. Anything else becomes NULL, which the C
# code rejects with an InvalidInput error.
num <- function(x) {
  if (is.numeric(x) || is.logical(x)) as.double(x) else NULL
}
one <- function(x) {
  if (length(x) == 1L && (is.numeric(x) || is.logical(x))) as.double(x) else NULL
}

#' Names of the constants
#' @export
constant_names <- c(
  Pi = 0L, E = 1L, Ln2 = 2L, Ln10 = 3L, Sqrt2 = 4L, Sqrt3 = 5L, GoldenRatio = 6L,
  EulerGamma = 7L, Catalan = 8L, Zeta3 = 9L, Khinchin = 10L, Glaisher = 11L
)

const_code <- function(name) {
  if (is.character(name) && length(name) == 1L) {
    code <- constant_names[name]
    if (is.na(code)) -1 else as.double(code)
  } else {
    one(name)
  }
}

#' Version of the C library
#' @export
expmath_version <- function() .Call(rm_r_version)

#' A mathematical constant as a double
#' @param name Name (see `constant_names`) or code 0 to 11.
#' @export
constant <- function(name) rm_value(.Call(rm_r_constant, const_code(name)))

#' A mathematical constant as a double-double pair
#' @param name Name (see `constant_names`) or code 0 to 11.
#' @return A vector `c(hi, lo)`.
#' @export
constant_dd <- function(name) rm_value(.Call(rm_r_constant_dd, const_code(name)))

#' Continued fraction terms of a number
#' @param x A number.
#' @param max_terms Room for the terms.
#' @return A list with `terms` and `complete`.
#' @export
cf_terms <- function(x, max_terms = 40) {
  v <- rm_value(.Call(rm_r_cf_terms, one(x), one(max_terms)))
  n <- v[1L]
  list(terms = v[seq_len(n) + 2L], complete = v[2L] != 0)
}

#' Convergents of a continued fraction
#' @param terms Terms of the fraction.
#' @return A list with the numerators `p` and the denominators `q`.
#' @export
convergents <- function(terms, p_len = length(terms), q_len = length(terms)) {
  v <- rm_value(.Call(rm_r_convergents, num(terms), one(p_len), one(q_len)))
  list(p = v[seq_len(p_len)], q = v[p_len + seq_len(q_len)])
}

#' Value of a continued fraction
#' @param terms Terms of the fraction.
#' @export
cf_value <- function(terms) rm_value(.Call(rm_r_cf_value, num(terms)))

#' Best fraction with a bounded denominator
#' @param x A number.
#' @param max_den Largest denominator.
#' @return A vector `c(p, q)`.
#' @export
best_rational <- function(x, max_den) rm_value(.Call(rm_r_best_rational, one(x), one(max_den)))

#' Simplest fraction within a tolerance
#' @param x A number.
#' @param tol Largest distance.
#' @return A vector `c(p, q)`.
#' @export
rational_within <- function(x, tol) rm_value(.Call(rm_r_rational_within, one(x), one(tol)))

#' Continued fraction of the square root of an integer
#' @param n A whole number.
#' @param max_terms Room for the repeating terms.
#' @return A list with `a0`, `period` and `terms` (at most one period).
#' @export
sqrt_cf <- function(n, max_terms = 64) {
  v <- rm_value(.Call(rm_r_sqrt_cf, one(n), one(max_terms)))
  list(a0 = v[1L], period = v[2L], terms = v[-(1:2)])
}

#' Smallest solution of x^2 - n y^2 = 1
#' @param n A whole number that is not a square.
#' @return A vector `c(x, y)`.
#' @export
pell <- function(n) rm_value(.Call(rm_r_pell, one(n)))

#' Smallest solution of x^2 - n y^2 = -1
#' @inheritParams pell
#' @export
pell_negative <- function(n) rm_value(.Call(rm_r_pell_negative, one(n)))

#' The k-th solution of x^2 - n y^2 = 1
#' @inheritParams pell
#' @param k Index of the solution.
#' @export
pell_nth <- function(n, k) rm_value(.Call(rm_r_pell_nth, one(n), one(k)))

#' Next solution of x^2 - n y^2 = 1 after (x, y)
#' @inheritParams pell
#' @param x,y A solution.
#' @export
pell_general_next <- function(n, x, y) rm_value(.Call(rm_r_pell_general_next, one(n), one(x), one(y)))

#' Solutions of x^2 - n y^2 = c
#' @inheritParams pell
#' @param c The right-hand side.
#' @param max_pairs Room for pairs.
#' @return A list with `count` (all solutions found) and the matrix `solutions` (x, y).
#' @export
pell_general <- function(n, c, max_pairs = 16) {
  v <- rm_value(.Call(rm_r_pell_general, one(n), one(c), one(max_pairs)))
  k <- (length(v) - 1L) %/% 2L
  list(count = v[1L], solutions = matrix(v[-1L], ncol = 2L, byrow = TRUE, dimnames = list(NULL, c("x", "y")))[seq_len(k), , drop = FALSE])
}

#' Pade approximant
#' @param c Series coefficients.
#' @param m,n Degrees of numerator and denominator.
#' @param work_len Size of the work space.
#' @return A list with `num` and `den`.
#' @export
pade <- function(c, m, n, work_len = (m + n + 1) * (m + n + 1) + 8) {
  v <- rm_value(.Call(rm_r_pade, num(c), one(m), one(n), one(work_len)))
  list(num = v[seq_len(m + 1)], den = v[m + 1 + seq_len(n + 1)])
}

#' Value of a rational function
#' @param num,den Coefficients, lowest power first.
#' @param x Point.
#' @export
pade_eval <- function(num, den, x) rm_value(.Call(rm_r_pade_eval, num(num), num(den), one(x)))

#' Integer relation between numbers
#' @param x Numbers.
#' @param max_coeff Largest coefficient.
#' @param max_iter Largest number of steps.
#' @param rel_len Room for the relation.
#' @return A list with `relation` and `iterations`.
#' @export
pslq <- function(x, max_coeff = 1000, max_iter = 1000, rel_len = length(x)) {
  v <- rm_value(.Call(rm_r_pslq, num(x), one(max_coeff), one(max_iter), one(rel_len)))
  list(relation = v[seq_len(rel_len)], iterations = v[rel_len + 1L])
}

#' Reduce an integer lattice basis
#' @param basis Whole numbers, row by row.
#' @param dim Number of columns of each row.
#' @return A list with `basis` and `swaps`.
#' @export
lll_reduce <- function(basis, dim) {
  v <- rm_value(.Call(rm_r_lll_reduce, num(basis), one(dim)))
  n <- length(v) - 1L
  list(basis = v[seq_len(n)], swaps = v[n + 1L])
}

#' Integer polynomial with a given root
#' @param x A number.
#' @param max_coeff Largest coefficient.
#' @param max_iter Largest number of steps.
#' @param coeffs_len Room for the coefficients (degree plus one).
#' @return Coefficients, lowest power first.
#' @export
find_poly <- function(x, max_coeff = 1000, max_iter = 1000, coeffs_len = 3) {
  rm_value(.Call(rm_r_find_poly, one(x), one(max_coeff), one(max_iter), one(coeffs_len)))
}

#' Integer combination of a basis that gives a number
#' @param x A number.
#' @param basis Numbers.
#' @param max_coeff Largest coefficient.
#' @param max_iter Largest number of steps.
#' @param coeffs_len Room for the coefficients.
#' @export
identify_linear <- function(x, basis, max_coeff = 1000, max_iter = 1000,
                            coeffs_len = length(basis) + 1L) {
  rm_value(.Call(rm_r_identify_linear, one(x), num(basis), one(max_coeff), one(max_iter), one(coeffs_len)))
}

#' Reciprocal, exp and log of a power series
#' @param f Coefficients, lowest power first.
#' @param n Number of coefficients wanted.
#' @name series
NULL

#' @rdname series
#' @export
series_reciprocal <- function(f, n = length(f)) rm_value(.Call(rm_r_series_reciprocal, num(f), one(n)))
#' @rdname series
#' @export
series_exp <- function(f, n = length(f)) rm_value(.Call(rm_r_series_exp, num(f), one(n)))
#' @rdname series
#' @export
series_log <- function(f, n = length(f)) rm_value(.Call(rm_r_series_log, num(f), one(n)))

#' Integer matrix forms
#' @param a Whole numbers, row by row.
#' @param cols Number of columns.
#' @name intmatrix
NULL

#' @rdname intmatrix
#' @return `hermite_normal_form` gives a list with `a` and `rank`.
#' @export
hermite_normal_form <- function(a, cols) {
  v <- rm_value(.Call(rm_r_hermite_normal_form, num(a), one(cols)))
  n <- length(v) - 1L
  list(a = v[seq_len(n)], rank = v[n + 1L])
}

#' @rdname intmatrix
#' @param diag_len Room for the diagonal.
#' @return `smith_normal_form` gives a list with `a`, `diag` and `rank`.
#' @export
smith_normal_form <- function(a, cols, diag_len = min(length(a) %/% max(cols, 1), cols)) {
  v <- rm_value(.Call(rm_r_smith_normal_form, num(a), one(cols), one(diag_len)))
  n <- length(v) - diag_len - 1L
  list(a = v[seq_len(n)], diag = v[n + seq_len(diag_len)], rank = v[n + diag_len + 1L])
}

#' @rdname intmatrix
#' @param kernel_len Room for the kernel vectors.
#' @return `integer_kernel` gives a list with `kernel` and `count`.
#' @export
integer_kernel <- function(a, cols, kernel_len = cols * cols) {
  v <- rm_value(.Call(rm_r_integer_kernel, num(a), one(cols), one(kernel_len)))
  list(kernel = v[seq_len(kernel_len)], count = v[kernel_len + 1L])
}

#' @rdname intmatrix
#' @param b Right-hand side.
#' @param x_len Room for the answer.
#' @return `solve_integer` gives the integer vector x with a x = b.
#' @export
solve_integer <- function(a, cols, b, x_len = cols) {
  rm_value(.Call(rm_r_solve_integer, num(a), one(cols), num(b), one(x_len)))
}

#' Simplest fraction between two fractions
#' @param p1,q1,p2,q2 Numerators and denominators of the ends.
#' @return A vector `c(p, q)`.
#' @export
simplest_between <- function(p1, q1, p2, q2) {
  rm_value(.Call(rm_r_simplest_between, one(p1), one(q1), one(p2), one(q2)))
}

#' Neighbours of a fraction in the Farey sequence
#' @param p,q The fraction.
#' @param n Order of the sequence.
#' @return A list with `left` and `right`, each `c(p, q)`.
#' @export
farey_neighbors <- function(p, q, n) {
  v <- rm_value(.Call(rm_r_farey_neighbors, one(p), one(q), one(n)))
  list(left = v[1:2], right = v[3:4])
}

#' Continued fraction of a quadratic irrational (p + sqrt(d)) / q
#' @param p,q,d The number.
#' @param max_terms Room for the terms.
#' @return A list with `prefix`, `period` and `terms`.
#' @export
quadratic_cf <- function(p, q, d, max_terms = 64) {
  v <- rm_value(.Call(rm_r_quadratic_cf, one(p), one(q), one(d), one(max_terms)))
  list(prefix = v[1L], period = v[2L], terms = v[-(1:2)])
}
