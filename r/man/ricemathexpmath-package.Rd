\name{ricemathexpmath-package}
\docType{package}
\alias{ricemathexpmath-package}
\alias{expmath_version}
\alias{constant_names}
\alias{constant}
\alias{constant_dd}
\alias{cf_terms}
\alias{convergents}
\alias{cf_value}
\alias{best_rational}
\alias{rational_within}
\alias{simplest_between}
\alias{farey_neighbors}
\alias{sqrt_cf}
\alias{quadratic_cf}
\alias{pell}
\alias{pell_negative}
\alias{pell_nth}
\alias{pell_general}
\alias{pell_general_next}
\alias{pade}
\alias{pade_eval}
\alias{series_reciprocal}
\alias{series_exp}
\alias{series_log}
\alias{pslq}
\alias{lll_reduce}
\alias{hermite_normal_form}
\alias{smith_normal_form}
\alias{integer_kernel}
\alias{solve_integer}
\alias{find_poly}
\alias{identify_linear}
\title{Continued fractions, Pell equations, Pade approximants and integer relations}
\description{
Calls the ricemath-expmath C library. A function that has no result raises an error of
class \code{ricemath_error} with the fields \code{kind}, \code{field} and \code{reason}.
All numbers are doubles and have no unit.
}
\usage{
expmath_version()
constant(name)
constant_dd(name)
cf_terms(x, max_terms = 40)
convergents(terms, p_len = length(terms), q_len = length(terms))
cf_value(terms)
best_rational(x, max_den)
rational_within(x, tol)
simplest_between(p1, q1, p2, q2)
farey_neighbors(p, q, n)
sqrt_cf(n, max_terms = 64)
quadratic_cf(p, q, d, max_terms = 64)
pell(n)
pell_negative(n)
pell_nth(n, k)
pell_general(n, c, max_pairs = 16)
pell_general_next(n, x, y)
pade(c, m, n, work_len = (m + n + 1) * (m + n + 1) + 8)
pade_eval(num, den, x)
series_reciprocal(f, n = length(f))
series_exp(f, n = length(f))
series_log(f, n = length(f))
pslq(x, max_coeff = 1000, max_iter = 1000, rel_len = length(x))
lll_reduce(basis, dim)
hermite_normal_form(a, cols)
smith_normal_form(a, cols, diag_len = min(length(a) \%/\% max(cols, 1), cols))
integer_kernel(a, cols, kernel_len = cols * cols)
solve_integer(a, cols, b, x_len = cols)
find_poly(x, max_coeff = 1000, max_iter = 1000, coeffs_len = 3)
identify_linear(x, basis, max_coeff = 1000, max_iter = 1000,
                coeffs_len = length(basis) + 1L)
}
\arguments{
\item{name}{A name from \code{constant_names}, or its code.}
\item{x, y}{A number, or a list of numbers for \code{pslq}; for \code{pell_general_next},
one solution.}
\item{terms, max_terms}{Continued fraction terms, and room for them.}
\item{p, q, p1, q1, p2, q2}{Numerators and denominators of fractions.}
\item{p_len, q_len, rel_len, diag_len, kernel_len, x_len, coeffs_len, work_len, max_pairs}{Room
for results and work space.}
\item{max_den, tol}{Largest denominator, or largest distance.}
\item{n, d, k, c, m}{Whole numbers of the equation or degrees; \code{c} is also the series
coefficients of \code{pade}; \code{n} is also the number of coefficients of a series.}
\item{num, den, f}{Polynomial or series coefficients, lowest power first.}
\item{max_coeff, max_iter}{Largest coefficient and largest number of steps.}
\item{basis, dim}{Lattice vectors row by row and their length, or known numbers.}
\item{a, b, cols}{A matrix row by row, a right-hand side, and the number of columns.}
}
\value{A number, a numeric vector or a list; see the package README.}
\examples{
best_rational(pi, 1000)
}
