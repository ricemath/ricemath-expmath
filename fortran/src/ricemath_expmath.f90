! Fortran binding of ricemath-expmath over its C library (capi/include/ricemath_expmath.h).
! Every subroutine ends with a status argument. It never stops the program:
! check status%ok() after each call.
! Whole numbers are integer(int64). Fortran has no unsigned types, so a value
! that does not fit gives the status invalid_input.
module ricemath_expmath
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: rm_ok = 0, rm_invalid_input = 1, rm_no_value = 2
  integer, parameter, public :: rm_null_pointer = 3, rm_panic = 4, rm_unknown_error = 5

  integer(c_int32_t), parameter, public :: rm_pi = 0, rm_e = 1, rm_ln2 = 2, rm_ln10 = 3
  integer(c_int32_t), parameter, public :: rm_sqrt2 = 4, rm_sqrt3 = 5, rm_golden_ratio = 6
  integer(c_int32_t), parameter, public :: rm_euler_gamma = 7, rm_catalan = 8, rm_zeta3 = 9
  integer(c_int32_t), parameter, public :: rm_khinchin = 10, rm_glaisher = 11

  ! The outcome of one call.
  type, public :: rm_status
    integer(c_int32_t) :: code = 0
    integer :: kind = rm_ok
    character(len=32) :: field = ''
    character(len=128) :: reason = ''
  contains
    procedure :: ok => status_ok
    procedure :: kind_name => status_kind_name
  end type rm_status

  ! Mirror of rm_expmath_error_detail.
  type, bind(c) :: c_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0, found = 0, index = 0
    real(c_double) :: expected_value = 0, found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type c_detail

  public :: expmath_version
  public :: constant_dd
  public :: convergents
  public :: sqrt_cf
  public :: pell
  public :: lll_reduce
  public :: hermite_normal_form
  public :: hermite_normal_form_f32
  public :: smith_normal_form
  public :: smith_normal_form_f32
  public :: integer_kernel
  public :: integer_kernel_f32
  public :: solve_integer
  public :: solve_integer_f32
  public :: pell_negative
  public :: pell_negative_f32
  public :: pell_nth
  public :: pell_nth_f32
  public :: pell_general_next
  public :: pell_general_next_f32
  public :: simplest_between
  public :: simplest_between_f32
  public :: farey_neighbors
  public :: farey_neighbors_f32
  public :: quadratic_cf
  public :: quadratic_cf_f32
  public :: pell_general
  public :: pell_general_f32
  public :: constant
  public :: cf_terms
  public :: cf_value
  public :: best_rational
  public :: rational_within
  public :: pade
  public :: pade_eval
  public :: pslq
  public :: find_poly
  public :: identify_linear
  public :: series_reciprocal
  public :: series_exp
  public :: series_log

  interface constant
    module procedure constant_f64, constant_f32
  end interface constant
  interface cf_terms
    module procedure cf_terms_f64, cf_terms_f32
  end interface cf_terms
  interface cf_value
    module procedure cf_value_f64, cf_value_f32
  end interface cf_value
  interface best_rational
    module procedure best_rational_f64, best_rational_f32
  end interface best_rational
  interface rational_within
    module procedure rational_within_f64, rational_within_f32
  end interface rational_within
  interface pade
    module procedure pade_f64, pade_f32
  end interface pade
  interface pade_eval
    module procedure pade_eval_f64, pade_eval_f32
  end interface pade_eval
  interface pslq
    module procedure pslq_f64, pslq_f32
  end interface pslq
  interface find_poly
    module procedure find_poly_f64, find_poly_f32
  end interface find_poly
  interface identify_linear
    module procedure identify_linear_f64, identify_linear_f32
  end interface identify_linear
  interface series_reciprocal
    module procedure series_reciprocal_f64, series_reciprocal_f32
  end interface series_reciprocal
  interface series_exp
    module procedure series_exp_f64, series_exp_f32
  end interface series_exp
  interface series_log
    module procedure series_log_f64, series_log_f32
  end interface series_log

  interface
  integer(c_int32_t) function c_error_kind(code) bind(c, name="rm_expmath_error_kind")
    import
    integer(c_int32_t), value :: code
  end function c_error_kind

  type(c_ptr) function c_error_kind_name(code) bind(c, name="rm_expmath_error_kind_name")
    import
    integer(c_int32_t), value :: code
  end function c_error_kind_name

  type(c_ptr) function c_version() bind(c, name="rm_expmath_version")
    import
  end function c_version

  pure integer(c_size_t) function c_strlen(s) bind(c, name="strlen")
    import
    type(c_ptr), value :: s
  end function c_strlen

  integer(c_int32_t) function c_constant(c, out, detail) &
      bind(c, name="rm_expmath_constant")
    import
    integer(c_int32_t), value :: c
    real(c_double), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_constant
  integer(c_int32_t) function c_constant_f32(c, out, detail) &
      bind(c, name="rm_expmath_constant_f32")
    import
    integer(c_int32_t), value :: c
    real(c_float), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_constant_f32
  integer(c_int32_t) function c_constant_dd(c, out_hi, out_lo, detail) &
      bind(c, name="rm_expmath_constant_dd")
    import
    integer(c_int32_t), value :: c
    real(c_double), intent(inout) :: out_hi
    real(c_double), intent(inout) :: out_lo
    type(c_detail), intent(inout) :: detail
  end function c_constant_dd
  integer(c_int32_t) function c_cf_terms(x, terms, terms_len, out_n, out_complete, detail) &
      bind(c, name="rm_expmath_cf_terms")
    import
    real(c_double), value :: x
    integer(c_int64_t), intent(inout) :: terms(*)
    integer(c_size_t), value :: terms_len
    integer(c_size_t), intent(inout) :: out_n
    integer(c_int32_t), intent(inout) :: out_complete
    type(c_detail), intent(inout) :: detail
  end function c_cf_terms
  integer(c_int32_t) function c_cf_terms_f32(x, terms, terms_len, out_n, out_complete, &
      detail) &
      bind(c, name="rm_expmath_cf_terms_f32")
    import
    real(c_float), value :: x
    integer(c_int64_t), intent(inout) :: terms(*)
    integer(c_size_t), value :: terms_len
    integer(c_size_t), intent(inout) :: out_n
    integer(c_int32_t), intent(inout) :: out_complete
    type(c_detail), intent(inout) :: detail
  end function c_cf_terms_f32
  integer(c_int32_t) function c_convergents(terms, terms_len, p, p_len, q, q_len, detail) &
      bind(c, name="rm_expmath_convergents")
    import
    integer(c_int64_t), intent(in) :: terms(*)
    integer(c_size_t), value :: terms_len
    integer(c_int64_t), intent(inout) :: p(*)
    integer(c_size_t), value :: p_len
    integer(c_int64_t), intent(inout) :: q(*)
    integer(c_size_t), value :: q_len
    type(c_detail), intent(inout) :: detail
  end function c_convergents
  integer(c_int32_t) function c_cf_value(terms, terms_len, out, detail) &
      bind(c, name="rm_expmath_cf_value")
    import
    integer(c_int64_t), intent(in) :: terms(*)
    integer(c_size_t), value :: terms_len
    real(c_double), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_cf_value
  integer(c_int32_t) function c_cf_value_f32(terms, terms_len, out, detail) &
      bind(c, name="rm_expmath_cf_value_f32")
    import
    integer(c_int64_t), intent(in) :: terms(*)
    integer(c_size_t), value :: terms_len
    real(c_float), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_cf_value_f32
  integer(c_int32_t) function c_best_rational(x, max_den, out_p, out_q, detail) &
      bind(c, name="rm_expmath_best_rational")
    import
    real(c_double), value :: x
    integer(c_int32_t), value :: max_den
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int32_t), intent(inout) :: out_q
    type(c_detail), intent(inout) :: detail
  end function c_best_rational
  integer(c_int32_t) function c_best_rational_f32(x, max_den, out_p, out_q, detail) &
      bind(c, name="rm_expmath_best_rational_f32")
    import
    real(c_float), value :: x
    integer(c_int32_t), value :: max_den
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int32_t), intent(inout) :: out_q
    type(c_detail), intent(inout) :: detail
  end function c_best_rational_f32
  integer(c_int32_t) function c_rational_within(x, tol, out_p, out_q, detail) &
      bind(c, name="rm_expmath_rational_within")
    import
    real(c_double), value :: x
    real(c_double), value :: tol
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int32_t), intent(inout) :: out_q
    type(c_detail), intent(inout) :: detail
  end function c_rational_within
  integer(c_int32_t) function c_rational_within_f32(x, tol, out_p, out_q, detail) &
      bind(c, name="rm_expmath_rational_within_f32")
    import
    real(c_float), value :: x
    real(c_float), value :: tol
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int32_t), intent(inout) :: out_q
    type(c_detail), intent(inout) :: detail
  end function c_rational_within_f32
  integer(c_int32_t) function c_sqrt_cf(n, terms, terms_len, out_a0, out_period, detail) &
      bind(c, name="rm_expmath_sqrt_cf")
    import
    integer(c_int64_t), value :: n
    integer(c_int64_t), intent(inout) :: terms(*)
    integer(c_size_t), value :: terms_len
    integer(c_int64_t), intent(inout) :: out_a0
    integer(c_size_t), intent(inout) :: out_period
    type(c_detail), intent(inout) :: detail
  end function c_sqrt_cf
  integer(c_int32_t) function c_pell(n, out_x, out_y, detail) &
      bind(c, name="rm_expmath_pell")
    import
    integer(c_int64_t), value :: n
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(c_detail), intent(inout) :: detail
  end function c_pell
  integer(c_int32_t) function c_pade(c, c_len, num, num_len, den, den_len, work, &
      work_len, detail) &
      bind(c, name="rm_expmath_pade")
    import
    real(c_double), intent(in) :: c(*)
    integer(c_size_t), value :: c_len
    real(c_double), intent(inout) :: num(*)
    integer(c_size_t), value :: num_len
    real(c_double), intent(inout) :: den(*)
    integer(c_size_t), value :: den_len
    real(c_double), intent(inout) :: work(*)
    integer(c_size_t), value :: work_len
    type(c_detail), intent(inout) :: detail
  end function c_pade
  integer(c_int32_t) function c_pade_f32(c, c_len, num, num_len, den, den_len, work, &
      work_len, detail) &
      bind(c, name="rm_expmath_pade_f32")
    import
    real(c_float), intent(in) :: c(*)
    integer(c_size_t), value :: c_len
    real(c_float), intent(inout) :: num(*)
    integer(c_size_t), value :: num_len
    real(c_float), intent(inout) :: den(*)
    integer(c_size_t), value :: den_len
    real(c_float), intent(inout) :: work(*)
    integer(c_size_t), value :: work_len
    type(c_detail), intent(inout) :: detail
  end function c_pade_f32
  integer(c_int32_t) function c_pade_eval(num, num_len, den, den_len, x, out, detail) &
      bind(c, name="rm_expmath_pade_eval")
    import
    real(c_double), intent(in) :: num(*)
    integer(c_size_t), value :: num_len
    real(c_double), intent(in) :: den(*)
    integer(c_size_t), value :: den_len
    real(c_double), value :: x
    real(c_double), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_pade_eval
  integer(c_int32_t) function c_pade_eval_f32(num, num_len, den, den_len, x, out, detail) &
      bind(c, name="rm_expmath_pade_eval_f32")
    import
    real(c_float), intent(in) :: num(*)
    integer(c_size_t), value :: num_len
    real(c_float), intent(in) :: den(*)
    integer(c_size_t), value :: den_len
    real(c_float), value :: x
    real(c_float), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_pade_eval_f32
  integer(c_int32_t) function c_pslq(x, x_len, max_coeff, max_iter, rel, rel_len, out, &
      detail) &
      bind(c, name="rm_expmath_pslq")
    import
    real(c_double), intent(in) :: x(*)
    integer(c_size_t), value :: x_len
    integer(c_int64_t), value :: max_coeff
    integer(c_int32_t), value :: max_iter
    integer(c_int64_t), intent(inout) :: rel(*)
    integer(c_size_t), value :: rel_len
    integer(c_int32_t), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_pslq
  integer(c_int32_t) function c_pslq_f32(x, x_len, max_coeff, max_iter, rel, rel_len, &
      out, detail) &
      bind(c, name="rm_expmath_pslq_f32")
    import
    real(c_float), intent(in) :: x(*)
    integer(c_size_t), value :: x_len
    integer(c_int64_t), value :: max_coeff
    integer(c_int32_t), value :: max_iter
    integer(c_int64_t), intent(inout) :: rel(*)
    integer(c_size_t), value :: rel_len
    integer(c_int32_t), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_pslq_f32
  integer(c_int32_t) function c_lll_reduce(basis, basis_len, dim, out, detail) &
      bind(c, name="rm_expmath_lll_reduce")
    import
    integer(c_int64_t), intent(inout) :: basis(*)
    integer(c_size_t), value :: basis_len
    integer(c_size_t), value :: dim
    integer(c_int32_t), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_lll_reduce
  integer(c_int32_t) function c_find_poly(x, max_coeff, max_iter, coeffs, coeffs_len, &
      detail) &
      bind(c, name="rm_expmath_find_poly")
    import
    real(c_double), value :: x
    integer(c_int64_t), value :: max_coeff
    integer(c_int32_t), value :: max_iter
    integer(c_int64_t), intent(inout) :: coeffs(*)
    integer(c_size_t), value :: coeffs_len
    type(c_detail), intent(inout) :: detail
  end function c_find_poly
  integer(c_int32_t) function c_find_poly_f32(x, max_coeff, max_iter, coeffs, coeffs_len, &
      detail) &
      bind(c, name="rm_expmath_find_poly_f32")
    import
    real(c_float), value :: x
    integer(c_int64_t), value :: max_coeff
    integer(c_int32_t), value :: max_iter
    integer(c_int64_t), intent(inout) :: coeffs(*)
    integer(c_size_t), value :: coeffs_len
    type(c_detail), intent(inout) :: detail
  end function c_find_poly_f32
  integer(c_int32_t) function c_identify_linear(x, basis, basis_len, max_coeff, max_iter, &
      coeffs, coeffs_len, detail) &
      bind(c, name="rm_expmath_identify_linear")
    import
    real(c_double), value :: x
    real(c_double), intent(in) :: basis(*)
    integer(c_size_t), value :: basis_len
    integer(c_int64_t), value :: max_coeff
    integer(c_int32_t), value :: max_iter
    integer(c_int64_t), intent(inout) :: coeffs(*)
    integer(c_size_t), value :: coeffs_len
    type(c_detail), intent(inout) :: detail
  end function c_identify_linear
  integer(c_int32_t) function c_identify_linear_f32(x, basis, basis_len, max_coeff, &
      max_iter, coeffs, coeffs_len, detail) &
      bind(c, name="rm_expmath_identify_linear_f32")
    import
    real(c_float), value :: x
    real(c_float), intent(in) :: basis(*)
    integer(c_size_t), value :: basis_len
    integer(c_int64_t), value :: max_coeff
    integer(c_int32_t), value :: max_iter
    integer(c_int64_t), intent(inout) :: coeffs(*)
    integer(c_size_t), value :: coeffs_len
    type(c_detail), intent(inout) :: detail
  end function c_identify_linear_f32
  integer(c_int32_t) function c_series_reciprocal(f, f_len, out, out_len, detail) &
      bind(c, name="rm_expmath_series_reciprocal")
    import
    real(c_double), intent(in) :: f(*)
    integer(c_size_t), value :: f_len
    real(c_double), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_detail), intent(inout) :: detail
  end function c_series_reciprocal
  integer(c_int32_t) function c_series_reciprocal_f32(f, f_len, out, out_len, detail) &
      bind(c, name="rm_expmath_series_reciprocal_f32")
    import
    real(c_float), intent(in) :: f(*)
    integer(c_size_t), value :: f_len
    real(c_float), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_detail), intent(inout) :: detail
  end function c_series_reciprocal_f32
  integer(c_int32_t) function c_series_exp(f, f_len, out, out_len, detail) &
      bind(c, name="rm_expmath_series_exp")
    import
    real(c_double), intent(in) :: f(*)
    integer(c_size_t), value :: f_len
    real(c_double), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_detail), intent(inout) :: detail
  end function c_series_exp
  integer(c_int32_t) function c_series_exp_f32(f, f_len, out, out_len, detail) &
      bind(c, name="rm_expmath_series_exp_f32")
    import
    real(c_float), intent(in) :: f(*)
    integer(c_size_t), value :: f_len
    real(c_float), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_detail), intent(inout) :: detail
  end function c_series_exp_f32
  integer(c_int32_t) function c_series_log(f, f_len, out, out_len, detail) &
      bind(c, name="rm_expmath_series_log")
    import
    real(c_double), intent(in) :: f(*)
    integer(c_size_t), value :: f_len
    real(c_double), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_detail), intent(inout) :: detail
  end function c_series_log
  integer(c_int32_t) function c_series_log_f32(f, f_len, out, out_len, detail) &
      bind(c, name="rm_expmath_series_log_f32")
    import
    real(c_float), intent(in) :: f(*)
    integer(c_size_t), value :: f_len
    real(c_float), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_detail), intent(inout) :: detail
  end function c_series_log_f32
  integer(c_int32_t) function c_hermite_normal_form(a, a_len, cols, out, detail) &
      bind(c, name="rm_expmath_hermite_normal_form")
    import
    integer(c_int64_t), intent(inout) :: a(*)
    integer(c_size_t), value :: a_len
    integer(c_size_t), value :: cols
    integer(c_size_t), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_hermite_normal_form
  integer(c_int32_t) function c_hermite_normal_form_f32(a, a_len, cols, out, detail) &
      bind(c, name="rm_expmath_hermite_normal_form_f32")
    import
    integer(c_int64_t), intent(inout) :: a(*)
    integer(c_size_t), value :: a_len
    integer(c_size_t), value :: cols
    integer(c_size_t), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_hermite_normal_form_f32
  integer(c_int32_t) function c_smith_normal_form(a, a_len, cols, diag, diag_len, out, &
      detail) &
      bind(c, name="rm_expmath_smith_normal_form")
    import
    integer(c_int64_t), intent(inout) :: a(*)
    integer(c_size_t), value :: a_len
    integer(c_size_t), value :: cols
    integer(c_int64_t), intent(inout) :: diag(*)
    integer(c_size_t), value :: diag_len
    integer(c_size_t), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_smith_normal_form
  integer(c_int32_t) function c_smith_normal_form_f32(a, a_len, cols, diag, diag_len, &
      out, detail) &
      bind(c, name="rm_expmath_smith_normal_form_f32")
    import
    integer(c_int64_t), intent(inout) :: a(*)
    integer(c_size_t), value :: a_len
    integer(c_size_t), value :: cols
    integer(c_int64_t), intent(inout) :: diag(*)
    integer(c_size_t), value :: diag_len
    integer(c_size_t), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_smith_normal_form_f32
  integer(c_int32_t) function c_integer_kernel(a, a_len, cols, kernel, kernel_len, out, &
      detail) &
      bind(c, name="rm_expmath_integer_kernel")
    import
    integer(c_int64_t), intent(in) :: a(*)
    integer(c_size_t), value :: a_len
    integer(c_size_t), value :: cols
    integer(c_int64_t), intent(inout) :: kernel(*)
    integer(c_size_t), value :: kernel_len
    integer(c_size_t), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_integer_kernel
  integer(c_int32_t) function c_integer_kernel_f32(a, a_len, cols, kernel, kernel_len, &
      out, detail) &
      bind(c, name="rm_expmath_integer_kernel_f32")
    import
    integer(c_int64_t), intent(in) :: a(*)
    integer(c_size_t), value :: a_len
    integer(c_size_t), value :: cols
    integer(c_int64_t), intent(inout) :: kernel(*)
    integer(c_size_t), value :: kernel_len
    integer(c_size_t), intent(inout) :: out
    type(c_detail), intent(inout) :: detail
  end function c_integer_kernel_f32
  integer(c_int32_t) function c_solve_integer(a, a_len, cols, b, b_len, x, x_len, detail) &
      bind(c, name="rm_expmath_solve_integer")
    import
    integer(c_int64_t), intent(in) :: a(*)
    integer(c_size_t), value :: a_len
    integer(c_size_t), value :: cols
    integer(c_int64_t), intent(in) :: b(*)
    integer(c_size_t), value :: b_len
    integer(c_int64_t), intent(inout) :: x(*)
    integer(c_size_t), value :: x_len
    type(c_detail), intent(inout) :: detail
  end function c_solve_integer
  integer(c_int32_t) function c_solve_integer_f32(a, a_len, cols, b, b_len, x, x_len, &
      detail) &
      bind(c, name="rm_expmath_solve_integer_f32")
    import
    integer(c_int64_t), intent(in) :: a(*)
    integer(c_size_t), value :: a_len
    integer(c_size_t), value :: cols
    integer(c_int64_t), intent(in) :: b(*)
    integer(c_size_t), value :: b_len
    integer(c_int64_t), intent(inout) :: x(*)
    integer(c_size_t), value :: x_len
    type(c_detail), intent(inout) :: detail
  end function c_solve_integer_f32
  integer(c_int32_t) function c_pell_negative(n, out_x, out_y, detail) &
      bind(c, name="rm_expmath_pell_negative")
    import
    integer(c_int64_t), value :: n
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(c_detail), intent(inout) :: detail
  end function c_pell_negative
  integer(c_int32_t) function c_pell_negative_f32(n, out_x, out_y, detail) &
      bind(c, name="rm_expmath_pell_negative_f32")
    import
    integer(c_int64_t), value :: n
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(c_detail), intent(inout) :: detail
  end function c_pell_negative_f32
  integer(c_int32_t) function c_pell_nth(n, k, out_x, out_y, detail) &
      bind(c, name="rm_expmath_pell_nth")
    import
    integer(c_int64_t), value :: n
    integer(c_int32_t), value :: k
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(c_detail), intent(inout) :: detail
  end function c_pell_nth
  integer(c_int32_t) function c_pell_nth_f32(n, k, out_x, out_y, detail) &
      bind(c, name="rm_expmath_pell_nth_f32")
    import
    integer(c_int64_t), value :: n
    integer(c_int32_t), value :: k
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(c_detail), intent(inout) :: detail
  end function c_pell_nth_f32
  integer(c_int32_t) function c_pell_general_next(n, x, y, out_x, out_y, detail) &
      bind(c, name="rm_expmath_pell_general_next")
    import
    integer(c_int64_t), value :: n
    integer(c_int64_t), value :: x
    integer(c_int64_t), value :: y
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(c_detail), intent(inout) :: detail
  end function c_pell_general_next
  integer(c_int32_t) function c_pell_general_next_f32(n, x, y, out_x, out_y, detail) &
      bind(c, name="rm_expmath_pell_general_next_f32")
    import
    integer(c_int64_t), value :: n
    integer(c_int64_t), value :: x
    integer(c_int64_t), value :: y
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(c_detail), intent(inout) :: detail
  end function c_pell_general_next_f32
  integer(c_int32_t) function c_simplest_between(p1, q1, p2, q2, out_p, out_q, detail) &
      bind(c, name="rm_expmath_simplest_between")
    import
    integer(c_int64_t), value :: p1
    integer(c_int32_t), value :: q1
    integer(c_int64_t), value :: p2
    integer(c_int32_t), value :: q2
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int32_t), intent(inout) :: out_q
    type(c_detail), intent(inout) :: detail
  end function c_simplest_between
  integer(c_int32_t) function c_simplest_between_f32(p1, q1, p2, q2, out_p, out_q, detail) &
      bind(c, name="rm_expmath_simplest_between_f32")
    import
    integer(c_int64_t), value :: p1
    integer(c_int32_t), value :: q1
    integer(c_int64_t), value :: p2
    integer(c_int32_t), value :: q2
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int32_t), intent(inout) :: out_q
    type(c_detail), intent(inout) :: detail
  end function c_simplest_between_f32
  integer(c_int32_t) function c_farey_neighbors(p, q, n, left_num, left_den, right_num, &
      right_den, detail) &
      bind(c, name="rm_expmath_farey_neighbors")
    import
    integer(c_int64_t), value :: p
    integer(c_int32_t), value :: q
    integer(c_int32_t), value :: n
    integer(c_int64_t), intent(inout) :: left_num
    integer(c_int32_t), intent(inout) :: left_den
    integer(c_int64_t), intent(inout) :: right_num
    integer(c_int32_t), intent(inout) :: right_den
    type(c_detail), intent(inout) :: detail
  end function c_farey_neighbors
  integer(c_int32_t) function c_farey_neighbors_f32(p, q, n, left_num, left_den, &
      right_num, right_den, detail) &
      bind(c, name="rm_expmath_farey_neighbors_f32")
    import
    integer(c_int64_t), value :: p
    integer(c_int32_t), value :: q
    integer(c_int32_t), value :: n
    integer(c_int64_t), intent(inout) :: left_num
    integer(c_int32_t), intent(inout) :: left_den
    integer(c_int64_t), intent(inout) :: right_num
    integer(c_int32_t), intent(inout) :: right_den
    type(c_detail), intent(inout) :: detail
  end function c_farey_neighbors_f32
  integer(c_int32_t) function c_quadratic_cf(p, q, d, terms, terms_len, out_k, &
      out_period, detail) &
      bind(c, name="rm_expmath_quadratic_cf")
    import
    integer(c_int64_t), value :: p
    integer(c_int64_t), value :: q
    integer(c_int64_t), value :: d
    integer(c_int64_t), intent(inout) :: terms(*)
    integer(c_size_t), value :: terms_len
    integer(c_size_t), intent(inout) :: out_k
    integer(c_size_t), intent(inout) :: out_period
    type(c_detail), intent(inout) :: detail
  end function c_quadratic_cf
  integer(c_int32_t) function c_quadratic_cf_f32(p, q, d, terms, terms_len, out_k, &
      out_period, detail) &
      bind(c, name="rm_expmath_quadratic_cf_f32")
    import
    integer(c_int64_t), value :: p
    integer(c_int64_t), value :: q
    integer(c_int64_t), value :: d
    integer(c_int64_t), intent(inout) :: terms(*)
    integer(c_size_t), value :: terms_len
    integer(c_size_t), intent(inout) :: out_k
    integer(c_size_t), intent(inout) :: out_period
    type(c_detail), intent(inout) :: detail
  end function c_quadratic_cf_f32
  integer(c_int32_t) function c_pell_general(n, c, out, out_len, out_count, detail) &
      bind(c, name="rm_expmath_pell_general")
    import
    integer(c_int64_t), value :: n
    integer(c_int64_t), value :: c
    integer(c_int64_t), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    integer(c_size_t), intent(inout) :: out_count
    type(c_detail), intent(inout) :: detail
  end function c_pell_general
  integer(c_int32_t) function c_pell_general_f32(n, c, out, out_len, out_count, detail) &
      bind(c, name="rm_expmath_pell_general_f32")
    import
    integer(c_int64_t), value :: n
    integer(c_int64_t), value :: c
    integer(c_int64_t), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    integer(c_size_t), intent(inout) :: out_count
    type(c_detail), intent(inout) :: detail
  end function c_pell_general_f32
  end interface

contains

  logical function status_ok(self)
    class(rm_status), intent(in) :: self
    status_ok = self%code == 0
  end function status_ok

  ! The name of the error kind, such as invalid_input.
  function status_kind_name(self) result(name)
    class(rm_status), intent(in) :: self
    character(len=:), allocatable :: name
    name = from_c(c_error_kind_name(self%code))
  end function status_kind_name

  ! The version of the C library.
  function expmath_version() result(version)
    character(len=:), allocatable :: version
    version = from_c(c_version())
  end function expmath_version

  function from_c(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n])
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = chars(i)
    end do
  end function from_c

  subroutine fill(status, detail)
    type(rm_status), intent(inout) :: status
    type(c_detail), intent(in) :: detail
    integer :: i
    status%kind = int(c_error_kind(status%code))
    do i = 1, 32
      if (detail%field(i) == c_null_char) exit
      status%field(i:i) = detail%field(i)
    end do
    do i = 1, 128
      if (detail%reason(i) == c_null_char) exit
      status%reason(i:i) = detail%reason(i)
    end do
  end subroutine fill

  ! A whole number that Fortran or the C type cannot hold.
  subroutine set_range(status, field)
    type(rm_status), intent(inout) :: status
    character(len=*), intent(in) :: field
    status%code = rm_invalid_input
    status%kind = rm_invalid_input
    status%field = field
    status%reason = 'out of range'
  end subroutine set_range

  pure integer(c_int32_t) function to_u32(v)
    integer(c_int64_t), intent(in) :: v
    if (v > 2147483647_c_int64_t) then
      to_u32 = int(v - 4294967296_c_int64_t, c_int32_t)
    else
      to_u32 = int(v, c_int32_t)
    end if
  end function to_u32

  pure integer(c_int64_t) function from_u32(v)
    integer(c_int32_t), intent(in) :: v
    from_u32 = modulo(int(v, c_int64_t), 4294967296_c_int64_t)
  end function from_u32

  subroutine constant_f64(c, out, status)
    integer(c_int32_t), intent(in) :: c
    real(c_double), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_constant(c, out, detail)
    call fill(status, detail)
  end subroutine constant_f64

  subroutine constant_f32(c, out, status)
    integer(c_int32_t), intent(in) :: c
    real(c_float), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_constant_f32(c, out, detail)
    call fill(status, detail)
  end subroutine constant_f32

  subroutine constant_dd(c, out_hi, out_lo, status)
    integer(c_int32_t), intent(in) :: c
    real(c_double), intent(inout) :: out_hi
    real(c_double), intent(inout) :: out_lo
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_constant_dd(c, out_hi, out_lo, detail)
    call fill(status, detail)
  end subroutine constant_dd

  subroutine cf_terms_f64(x, terms, out_n, out_complete, status)
    real(c_double), intent(in) :: x
    integer(c_int64_t), intent(inout) :: terms(:)
    integer(c_int64_t), intent(inout) :: out_n
    logical, intent(inout) :: out_complete
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out_n
    integer(c_int32_t) :: c_out_complete
    c_out_n = 0
    c_out_complete = merge(1, 0, out_complete)
    status%code = c_cf_terms(x, terms, size(terms, kind=c_size_t), c_out_n, &
      c_out_complete, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_n < 0) then
        call set_range(status, 'out_n')
      else
        out_n = c_out_n
      end if
    end if
    out_complete = c_out_complete /= 0
  end subroutine cf_terms_f64

  subroutine cf_terms_f32(x, terms, out_n, out_complete, status)
    real(c_float), intent(in) :: x
    integer(c_int64_t), intent(inout) :: terms(:)
    integer(c_int64_t), intent(inout) :: out_n
    logical, intent(inout) :: out_complete
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out_n
    integer(c_int32_t) :: c_out_complete
    c_out_n = 0
    c_out_complete = merge(1, 0, out_complete)
    status%code = c_cf_terms_f32(x, terms, size(terms, kind=c_size_t), c_out_n, &
      c_out_complete, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_n < 0) then
        call set_range(status, 'out_n')
      else
        out_n = c_out_n
      end if
    end if
    out_complete = c_out_complete /= 0
  end subroutine cf_terms_f32

  subroutine convergents(terms, p, q, status)
    integer(c_int64_t), intent(in) :: terms(:)
    integer(c_int64_t), intent(inout) :: p(:)
    integer(c_int64_t), intent(inout) :: q(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_convergents(terms, size(terms, kind=c_size_t), p, &
      size(p, kind=c_size_t), q, size(q, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine convergents

  subroutine cf_value_f64(terms, out, status)
    integer(c_int64_t), intent(in) :: terms(:)
    real(c_double), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_cf_value(terms, size(terms, kind=c_size_t), out, detail)
    call fill(status, detail)
  end subroutine cf_value_f64

  subroutine cf_value_f32(terms, out, status)
    integer(c_int64_t), intent(in) :: terms(:)
    real(c_float), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_cf_value_f32(terms, size(terms, kind=c_size_t), out, detail)
    call fill(status, detail)
  end subroutine cf_value_f32

  subroutine best_rational_f64(x, max_den, out_p, out_q, status)
    real(c_double), intent(in) :: x
    integer(c_int64_t), intent(in) :: max_den
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int64_t), intent(inout) :: out_q
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_out_q
    if (max_den < 0 .or. max_den > 4294967295_c_int64_t) then
      call set_range(status, 'max_den')
      return
    end if
    c_out_q = 0
    status%code = c_best_rational(x, to_u32(max_den), out_p, c_out_q, detail)
    call fill(status, detail)
    if (status%code == 0) out_q = from_u32(c_out_q)
  end subroutine best_rational_f64

  subroutine best_rational_f32(x, max_den, out_p, out_q, status)
    real(c_float), intent(in) :: x
    integer(c_int64_t), intent(in) :: max_den
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int64_t), intent(inout) :: out_q
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_out_q
    if (max_den < 0 .or. max_den > 4294967295_c_int64_t) then
      call set_range(status, 'max_den')
      return
    end if
    c_out_q = 0
    status%code = c_best_rational_f32(x, to_u32(max_den), out_p, c_out_q, detail)
    call fill(status, detail)
    if (status%code == 0) out_q = from_u32(c_out_q)
  end subroutine best_rational_f32

  subroutine rational_within_f64(x, tol, out_p, out_q, status)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: tol
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int64_t), intent(inout) :: out_q
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_out_q
    c_out_q = 0
    status%code = c_rational_within(x, tol, out_p, c_out_q, detail)
    call fill(status, detail)
    if (status%code == 0) out_q = from_u32(c_out_q)
  end subroutine rational_within_f64

  subroutine rational_within_f32(x, tol, out_p, out_q, status)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: tol
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int64_t), intent(inout) :: out_q
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_out_q
    c_out_q = 0
    status%code = c_rational_within_f32(x, tol, out_p, c_out_q, detail)
    call fill(status, detail)
    if (status%code == 0) out_q = from_u32(c_out_q)
  end subroutine rational_within_f32

  subroutine sqrt_cf(n, terms, out_a0, out_period, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(inout) :: terms(:)
    integer(c_int64_t), intent(inout) :: out_a0
    integer(c_int64_t), intent(inout) :: out_period
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int64_t) :: c_out_a0
    integer(c_size_t) :: c_out_period
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    c_out_a0 = 0
    c_out_period = 0
    status%code = c_sqrt_cf(int(n, c_int64_t), terms, size(terms, kind=c_size_t), &
      c_out_a0, c_out_period, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_a0 < 0) then
        call set_range(status, 'out_a0')
      else
        out_a0 = c_out_a0
      end if
    end if
    if (status%code == 0) then
      if (c_out_period < 0) then
        call set_range(status, 'out_period')
      else
        out_period = c_out_period
      end if
    end if
  end subroutine sqrt_cf

  subroutine pell(n, out_x, out_y, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int64_t) :: c_out_x
    integer(c_int64_t) :: c_out_y
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    c_out_x = 0
    c_out_y = 0
    status%code = c_pell(int(n, c_int64_t), c_out_x, c_out_y, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_x < 0) then
        call set_range(status, 'out_x')
      else
        out_x = c_out_x
      end if
    end if
    if (status%code == 0) then
      if (c_out_y < 0) then
        call set_range(status, 'out_y')
      else
        out_y = c_out_y
      end if
    end if
  end subroutine pell

  subroutine pade_f64(c, num, den, work, status)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(inout) :: num(:)
    real(c_double), intent(inout) :: den(:)
    real(c_double), intent(inout) :: work(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_pade(c, size(c, kind=c_size_t), num, size(num, kind=c_size_t), den, &
      size(den, kind=c_size_t), work, size(work, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine pade_f64

  subroutine pade_f32(c, num, den, work, status)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(inout) :: num(:)
    real(c_float), intent(inout) :: den(:)
    real(c_float), intent(inout) :: work(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_pade_f32(c, size(c, kind=c_size_t), num, size(num, kind=c_size_t), &
      den, size(den, kind=c_size_t), work, size(work, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine pade_f32

  subroutine pade_eval_f64(num, den, x, out, status)
    real(c_double), intent(in) :: num(:)
    real(c_double), intent(in) :: den(:)
    real(c_double), intent(in) :: x
    real(c_double), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_pade_eval(num, size(num, kind=c_size_t), den, &
      size(den, kind=c_size_t), x, out, detail)
    call fill(status, detail)
  end subroutine pade_eval_f64

  subroutine pade_eval_f32(num, den, x, out, status)
    real(c_float), intent(in) :: num(:)
    real(c_float), intent(in) :: den(:)
    real(c_float), intent(in) :: x
    real(c_float), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_pade_eval_f32(num, size(num, kind=c_size_t), den, &
      size(den, kind=c_size_t), x, out, detail)
    call fill(status, detail)
  end subroutine pade_eval_f32

  subroutine pslq_f64(x, max_coeff, max_iter, rel, out, status)
    real(c_double), intent(in) :: x(:)
    integer(c_int64_t), intent(in) :: max_coeff
    integer(c_int64_t), intent(in) :: max_iter
    integer(c_int64_t), intent(inout) :: rel(:)
    integer(c_int64_t), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_out
    if (max_iter < 0 .or. max_iter > 4294967295_c_int64_t) then
      call set_range(status, 'max_iter')
      return
    end if
    c_out = 0
    status%code = c_pslq(x, size(x, kind=c_size_t), max_coeff, to_u32(max_iter), rel, &
      size(rel, kind=c_size_t), c_out, detail)
    call fill(status, detail)
    if (status%code == 0) out = from_u32(c_out)
  end subroutine pslq_f64

  subroutine pslq_f32(x, max_coeff, max_iter, rel, out, status)
    real(c_float), intent(in) :: x(:)
    integer(c_int64_t), intent(in) :: max_coeff
    integer(c_int64_t), intent(in) :: max_iter
    integer(c_int64_t), intent(inout) :: rel(:)
    integer(c_int64_t), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_out
    if (max_iter < 0 .or. max_iter > 4294967295_c_int64_t) then
      call set_range(status, 'max_iter')
      return
    end if
    c_out = 0
    status%code = c_pslq_f32(x, size(x, kind=c_size_t), max_coeff, to_u32(max_iter), rel, &
      size(rel, kind=c_size_t), c_out, detail)
    call fill(status, detail)
    if (status%code == 0) out = from_u32(c_out)
  end subroutine pslq_f32

  subroutine lll_reduce(basis, dim, out, status)
    integer(c_int64_t), intent(inout) :: basis(:)
    integer(c_int64_t), intent(in) :: dim
    integer(c_int64_t), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_out
    if (dim < 0) then
      call set_range(status, 'dim')
      return
    end if
    c_out = 0
    status%code = c_lll_reduce(basis, size(basis, kind=c_size_t), int(dim, c_size_t), &
      c_out, detail)
    call fill(status, detail)
    if (status%code == 0) out = from_u32(c_out)
  end subroutine lll_reduce

  subroutine find_poly_f64(x, max_coeff, max_iter, coeffs, status)
    real(c_double), intent(in) :: x
    integer(c_int64_t), intent(in) :: max_coeff
    integer(c_int64_t), intent(in) :: max_iter
    integer(c_int64_t), intent(inout) :: coeffs(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    if (max_iter < 0 .or. max_iter > 4294967295_c_int64_t) then
      call set_range(status, 'max_iter')
      return
    end if
    status%code = c_find_poly(x, max_coeff, to_u32(max_iter), coeffs, &
      size(coeffs, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine find_poly_f64

  subroutine find_poly_f32(x, max_coeff, max_iter, coeffs, status)
    real(c_float), intent(in) :: x
    integer(c_int64_t), intent(in) :: max_coeff
    integer(c_int64_t), intent(in) :: max_iter
    integer(c_int64_t), intent(inout) :: coeffs(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    if (max_iter < 0 .or. max_iter > 4294967295_c_int64_t) then
      call set_range(status, 'max_iter')
      return
    end if
    status%code = c_find_poly_f32(x, max_coeff, to_u32(max_iter), coeffs, &
      size(coeffs, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine find_poly_f32

  subroutine identify_linear_f64(x, basis, max_coeff, max_iter, coeffs, status)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: basis(:)
    integer(c_int64_t), intent(in) :: max_coeff
    integer(c_int64_t), intent(in) :: max_iter
    integer(c_int64_t), intent(inout) :: coeffs(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    if (max_iter < 0 .or. max_iter > 4294967295_c_int64_t) then
      call set_range(status, 'max_iter')
      return
    end if
    status%code = c_identify_linear(x, basis, size(basis, kind=c_size_t), max_coeff, &
      to_u32(max_iter), coeffs, size(coeffs, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine identify_linear_f64

  subroutine identify_linear_f32(x, basis, max_coeff, max_iter, coeffs, status)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: basis(:)
    integer(c_int64_t), intent(in) :: max_coeff
    integer(c_int64_t), intent(in) :: max_iter
    integer(c_int64_t), intent(inout) :: coeffs(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    if (max_iter < 0 .or. max_iter > 4294967295_c_int64_t) then
      call set_range(status, 'max_iter')
      return
    end if
    status%code = c_identify_linear_f32(x, basis, size(basis, kind=c_size_t), max_coeff, &
      to_u32(max_iter), coeffs, size(coeffs, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine identify_linear_f32

  subroutine series_reciprocal_f64(f, out, status)
    real(c_double), intent(in) :: f(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_series_reciprocal(f, size(f, kind=c_size_t), out, &
      size(out, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine series_reciprocal_f64

  subroutine series_reciprocal_f32(f, out, status)
    real(c_float), intent(in) :: f(:)
    real(c_float), intent(inout) :: out(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_series_reciprocal_f32(f, size(f, kind=c_size_t), out, &
      size(out, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine series_reciprocal_f32

  subroutine series_exp_f64(f, out, status)
    real(c_double), intent(in) :: f(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_series_exp(f, size(f, kind=c_size_t), out, size(out, kind=c_size_t), &
      detail)
    call fill(status, detail)
  end subroutine series_exp_f64

  subroutine series_exp_f32(f, out, status)
    real(c_float), intent(in) :: f(:)
    real(c_float), intent(inout) :: out(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_series_exp_f32(f, size(f, kind=c_size_t), out, &
      size(out, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine series_exp_f32

  subroutine series_log_f64(f, out, status)
    real(c_double), intent(in) :: f(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_series_log(f, size(f, kind=c_size_t), out, size(out, kind=c_size_t), &
      detail)
    call fill(status, detail)
  end subroutine series_log_f64

  subroutine series_log_f32(f, out, status)
    real(c_float), intent(in) :: f(:)
    real(c_float), intent(inout) :: out(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    status%code = c_series_log_f32(f, size(f, kind=c_size_t), out, &
      size(out, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine series_log_f32

  subroutine hermite_normal_form(a, cols, out, status)
    integer(c_int64_t), intent(inout) :: a(:)
    integer(c_int64_t), intent(in) :: cols
    integer(c_int64_t), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out
    if (cols < 0) then
      call set_range(status, 'cols')
      return
    end if
    c_out = 0
    status%code = c_hermite_normal_form(a, size(a, kind=c_size_t), int(cols, c_size_t), &
      c_out, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out < 0) then
        call set_range(status, 'out')
      else
        out = c_out
      end if
    end if
  end subroutine hermite_normal_form

  subroutine hermite_normal_form_f32(a, cols, out, status)
    integer(c_int64_t), intent(inout) :: a(:)
    integer(c_int64_t), intent(in) :: cols
    integer(c_int64_t), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out
    if (cols < 0) then
      call set_range(status, 'cols')
      return
    end if
    c_out = 0
    status%code = c_hermite_normal_form_f32(a, size(a, kind=c_size_t), &
      int(cols, c_size_t), c_out, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out < 0) then
        call set_range(status, 'out')
      else
        out = c_out
      end if
    end if
  end subroutine hermite_normal_form_f32

  subroutine smith_normal_form(a, cols, diag, out, status)
    integer(c_int64_t), intent(inout) :: a(:)
    integer(c_int64_t), intent(in) :: cols
    integer(c_int64_t), intent(inout) :: diag(:)
    integer(c_int64_t), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out
    if (cols < 0) then
      call set_range(status, 'cols')
      return
    end if
    c_out = 0
    status%code = c_smith_normal_form(a, size(a, kind=c_size_t), int(cols, c_size_t), &
      diag, size(diag, kind=c_size_t), c_out, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out < 0) then
        call set_range(status, 'out')
      else
        out = c_out
      end if
    end if
  end subroutine smith_normal_form

  subroutine smith_normal_form_f32(a, cols, diag, out, status)
    integer(c_int64_t), intent(inout) :: a(:)
    integer(c_int64_t), intent(in) :: cols
    integer(c_int64_t), intent(inout) :: diag(:)
    integer(c_int64_t), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out
    if (cols < 0) then
      call set_range(status, 'cols')
      return
    end if
    c_out = 0
    status%code = c_smith_normal_form_f32(a, size(a, kind=c_size_t), int(cols, c_size_t), &
      diag, size(diag, kind=c_size_t), c_out, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out < 0) then
        call set_range(status, 'out')
      else
        out = c_out
      end if
    end if
  end subroutine smith_normal_form_f32

  subroutine integer_kernel(a, cols, kernel, out, status)
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: cols
    integer(c_int64_t), intent(inout) :: kernel(:)
    integer(c_int64_t), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out
    if (cols < 0) then
      call set_range(status, 'cols')
      return
    end if
    c_out = 0
    status%code = c_integer_kernel(a, size(a, kind=c_size_t), int(cols, c_size_t), &
      kernel, size(kernel, kind=c_size_t), c_out, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out < 0) then
        call set_range(status, 'out')
      else
        out = c_out
      end if
    end if
  end subroutine integer_kernel

  subroutine integer_kernel_f32(a, cols, kernel, out, status)
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: cols
    integer(c_int64_t), intent(inout) :: kernel(:)
    integer(c_int64_t), intent(inout) :: out
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out
    if (cols < 0) then
      call set_range(status, 'cols')
      return
    end if
    c_out = 0
    status%code = c_integer_kernel_f32(a, size(a, kind=c_size_t), int(cols, c_size_t), &
      kernel, size(kernel, kind=c_size_t), c_out, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out < 0) then
        call set_range(status, 'out')
      else
        out = c_out
      end if
    end if
  end subroutine integer_kernel_f32

  subroutine solve_integer(a, cols, b, x, status)
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: cols
    integer(c_int64_t), intent(in) :: b(:)
    integer(c_int64_t), intent(inout) :: x(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    if (cols < 0) then
      call set_range(status, 'cols')
      return
    end if
    status%code = c_solve_integer(a, size(a, kind=c_size_t), int(cols, c_size_t), b, &
      size(b, kind=c_size_t), x, size(x, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine solve_integer

  subroutine solve_integer_f32(a, cols, b, x, status)
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: cols
    integer(c_int64_t), intent(in) :: b(:)
    integer(c_int64_t), intent(inout) :: x(:)
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    if (cols < 0) then
      call set_range(status, 'cols')
      return
    end if
    status%code = c_solve_integer_f32(a, size(a, kind=c_size_t), int(cols, c_size_t), b, &
      size(b, kind=c_size_t), x, size(x, kind=c_size_t), detail)
    call fill(status, detail)
  end subroutine solve_integer_f32

  subroutine pell_negative(n, out_x, out_y, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int64_t) :: c_out_x
    integer(c_int64_t) :: c_out_y
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    c_out_x = 0
    c_out_y = 0
    status%code = c_pell_negative(int(n, c_int64_t), c_out_x, c_out_y, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_x < 0) then
        call set_range(status, 'out_x')
      else
        out_x = c_out_x
      end if
    end if
    if (status%code == 0) then
      if (c_out_y < 0) then
        call set_range(status, 'out_y')
      else
        out_y = c_out_y
      end if
    end if
  end subroutine pell_negative

  subroutine pell_negative_f32(n, out_x, out_y, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int64_t) :: c_out_x
    integer(c_int64_t) :: c_out_y
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    c_out_x = 0
    c_out_y = 0
    status%code = c_pell_negative_f32(int(n, c_int64_t), c_out_x, c_out_y, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_x < 0) then
        call set_range(status, 'out_x')
      else
        out_x = c_out_x
      end if
    end if
    if (status%code == 0) then
      if (c_out_y < 0) then
        call set_range(status, 'out_y')
      else
        out_y = c_out_y
      end if
    end if
  end subroutine pell_negative_f32

  subroutine pell_nth(n, k, out_x, out_y, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: k
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int64_t) :: c_out_x
    integer(c_int64_t) :: c_out_y
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    if (k < 0 .or. k > 4294967295_c_int64_t) then
      call set_range(status, 'k')
      return
    end if
    c_out_x = 0
    c_out_y = 0
    status%code = c_pell_nth(int(n, c_int64_t), to_u32(k), c_out_x, c_out_y, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_x < 0) then
        call set_range(status, 'out_x')
      else
        out_x = c_out_x
      end if
    end if
    if (status%code == 0) then
      if (c_out_y < 0) then
        call set_range(status, 'out_y')
      else
        out_y = c_out_y
      end if
    end if
  end subroutine pell_nth

  subroutine pell_nth_f32(n, k, out_x, out_y, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: k
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int64_t) :: c_out_x
    integer(c_int64_t) :: c_out_y
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    if (k < 0 .or. k > 4294967295_c_int64_t) then
      call set_range(status, 'k')
      return
    end if
    c_out_x = 0
    c_out_y = 0
    status%code = c_pell_nth_f32(int(n, c_int64_t), to_u32(k), c_out_x, c_out_y, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_x < 0) then
        call set_range(status, 'out_x')
      else
        out_x = c_out_x
      end if
    end if
    if (status%code == 0) then
      if (c_out_y < 0) then
        call set_range(status, 'out_y')
      else
        out_y = c_out_y
      end if
    end if
  end subroutine pell_nth_f32

  subroutine pell_general_next(n, x, y, out_x, out_y, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: x
    integer(c_int64_t), intent(in) :: y
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int64_t) :: c_out_x
    integer(c_int64_t) :: c_out_y
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    if (x < 0) then
      call set_range(status, 'x')
      return
    end if
    if (y < 0) then
      call set_range(status, 'y')
      return
    end if
    c_out_x = 0
    c_out_y = 0
    status%code = c_pell_general_next(int(n, c_int64_t), int(x, c_int64_t), &
      int(y, c_int64_t), c_out_x, c_out_y, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_x < 0) then
        call set_range(status, 'out_x')
      else
        out_x = c_out_x
      end if
    end if
    if (status%code == 0) then
      if (c_out_y < 0) then
        call set_range(status, 'out_y')
      else
        out_y = c_out_y
      end if
    end if
  end subroutine pell_general_next

  subroutine pell_general_next_f32(n, x, y, out_x, out_y, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: x
    integer(c_int64_t), intent(in) :: y
    integer(c_int64_t), intent(inout) :: out_x
    integer(c_int64_t), intent(inout) :: out_y
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int64_t) :: c_out_x
    integer(c_int64_t) :: c_out_y
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    if (x < 0) then
      call set_range(status, 'x')
      return
    end if
    if (y < 0) then
      call set_range(status, 'y')
      return
    end if
    c_out_x = 0
    c_out_y = 0
    status%code = c_pell_general_next_f32(int(n, c_int64_t), int(x, c_int64_t), &
      int(y, c_int64_t), c_out_x, c_out_y, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_x < 0) then
        call set_range(status, 'out_x')
      else
        out_x = c_out_x
      end if
    end if
    if (status%code == 0) then
      if (c_out_y < 0) then
        call set_range(status, 'out_y')
      else
        out_y = c_out_y
      end if
    end if
  end subroutine pell_general_next_f32

  subroutine simplest_between(p1, q1, p2, q2, out_p, out_q, status)
    integer(c_int64_t), intent(in) :: p1
    integer(c_int64_t), intent(in) :: q1
    integer(c_int64_t), intent(in) :: p2
    integer(c_int64_t), intent(in) :: q2
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int64_t), intent(inout) :: out_q
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_out_q
    if (q1 < 0 .or. q1 > 4294967295_c_int64_t) then
      call set_range(status, 'q1')
      return
    end if
    if (q2 < 0 .or. q2 > 4294967295_c_int64_t) then
      call set_range(status, 'q2')
      return
    end if
    c_out_q = 0
    status%code = c_simplest_between(p1, to_u32(q1), p2, to_u32(q2), out_p, c_out_q, &
      detail)
    call fill(status, detail)
    if (status%code == 0) out_q = from_u32(c_out_q)
  end subroutine simplest_between

  subroutine simplest_between_f32(p1, q1, p2, q2, out_p, out_q, status)
    integer(c_int64_t), intent(in) :: p1
    integer(c_int64_t), intent(in) :: q1
    integer(c_int64_t), intent(in) :: p2
    integer(c_int64_t), intent(in) :: q2
    integer(c_int64_t), intent(inout) :: out_p
    integer(c_int64_t), intent(inout) :: out_q
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_out_q
    if (q1 < 0 .or. q1 > 4294967295_c_int64_t) then
      call set_range(status, 'q1')
      return
    end if
    if (q2 < 0 .or. q2 > 4294967295_c_int64_t) then
      call set_range(status, 'q2')
      return
    end if
    c_out_q = 0
    status%code = c_simplest_between_f32(p1, to_u32(q1), p2, to_u32(q2), out_p, c_out_q, &
      detail)
    call fill(status, detail)
    if (status%code == 0) out_q = from_u32(c_out_q)
  end subroutine simplest_between_f32

  subroutine farey_neighbors(p, q, n, left_num, left_den, right_num, right_den, status)
    integer(c_int64_t), intent(in) :: p
    integer(c_int64_t), intent(in) :: q
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(inout) :: left_num
    integer(c_int64_t), intent(inout) :: left_den
    integer(c_int64_t), intent(inout) :: right_num
    integer(c_int64_t), intent(inout) :: right_den
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_left_den
    integer(c_int32_t) :: c_right_den
    if (q < 0 .or. q > 4294967295_c_int64_t) then
      call set_range(status, 'q')
      return
    end if
    if (n < 0 .or. n > 4294967295_c_int64_t) then
      call set_range(status, 'n')
      return
    end if
    c_left_den = 0
    c_right_den = 0
    status%code = c_farey_neighbors(p, to_u32(q), to_u32(n), left_num, c_left_den, &
      right_num, c_right_den, detail)
    call fill(status, detail)
    if (status%code == 0) left_den = from_u32(c_left_den)
    if (status%code == 0) right_den = from_u32(c_right_den)
  end subroutine farey_neighbors

  subroutine farey_neighbors_f32(p, q, n, left_num, left_den, right_num, right_den, &
      status)
    integer(c_int64_t), intent(in) :: p
    integer(c_int64_t), intent(in) :: q
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(inout) :: left_num
    integer(c_int64_t), intent(inout) :: left_den
    integer(c_int64_t), intent(inout) :: right_num
    integer(c_int64_t), intent(inout) :: right_den
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_int32_t) :: c_left_den
    integer(c_int32_t) :: c_right_den
    if (q < 0 .or. q > 4294967295_c_int64_t) then
      call set_range(status, 'q')
      return
    end if
    if (n < 0 .or. n > 4294967295_c_int64_t) then
      call set_range(status, 'n')
      return
    end if
    c_left_den = 0
    c_right_den = 0
    status%code = c_farey_neighbors_f32(p, to_u32(q), to_u32(n), left_num, c_left_den, &
      right_num, c_right_den, detail)
    call fill(status, detail)
    if (status%code == 0) left_den = from_u32(c_left_den)
    if (status%code == 0) right_den = from_u32(c_right_den)
  end subroutine farey_neighbors_f32

  subroutine quadratic_cf(p, q, d, terms, out_k, out_period, status)
    integer(c_int64_t), intent(in) :: p
    integer(c_int64_t), intent(in) :: q
    integer(c_int64_t), intent(in) :: d
    integer(c_int64_t), intent(inout) :: terms(:)
    integer(c_int64_t), intent(inout) :: out_k
    integer(c_int64_t), intent(inout) :: out_period
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out_k
    integer(c_size_t) :: c_out_period
    if (d < 0) then
      call set_range(status, 'd')
      return
    end if
    c_out_k = 0
    c_out_period = 0
    status%code = c_quadratic_cf(p, q, int(d, c_int64_t), terms, &
      size(terms, kind=c_size_t), c_out_k, c_out_period, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_k < 0) then
        call set_range(status, 'out_k')
      else
        out_k = c_out_k
      end if
    end if
    if (status%code == 0) then
      if (c_out_period < 0) then
        call set_range(status, 'out_period')
      else
        out_period = c_out_period
      end if
    end if
  end subroutine quadratic_cf

  subroutine quadratic_cf_f32(p, q, d, terms, out_k, out_period, status)
    integer(c_int64_t), intent(in) :: p
    integer(c_int64_t), intent(in) :: q
    integer(c_int64_t), intent(in) :: d
    integer(c_int64_t), intent(inout) :: terms(:)
    integer(c_int64_t), intent(inout) :: out_k
    integer(c_int64_t), intent(inout) :: out_period
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out_k
    integer(c_size_t) :: c_out_period
    if (d < 0) then
      call set_range(status, 'd')
      return
    end if
    c_out_k = 0
    c_out_period = 0
    status%code = c_quadratic_cf_f32(p, q, int(d, c_int64_t), terms, &
      size(terms, kind=c_size_t), c_out_k, c_out_period, detail)
    call fill(status, detail)
    if (status%code == 0) then
      if (c_out_k < 0) then
        call set_range(status, 'out_k')
      else
        out_k = c_out_k
      end if
    end if
    if (status%code == 0) then
      if (c_out_period < 0) then
        call set_range(status, 'out_period')
      else
        out_period = c_out_period
      end if
    end if
  end subroutine quadratic_cf_f32

  subroutine pell_general(n, c, out, out_count, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: c
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int64_t), intent(inout) :: out_count
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out_count
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    c_out_count = 0
    status%code = c_pell_general(int(n, c_int64_t), c, out, &
      size(out, kind=c_size_t) / 2_c_size_t, c_out_count, detail)
    call fill(status, detail)
    if (any(out < 0)) call set_range(status, 'out')
    if (status%code == 0) then
      if (c_out_count < 0) then
        call set_range(status, 'out_count')
      else
        out_count = c_out_count
      end if
    end if
  end subroutine pell_general

  subroutine pell_general_f32(n, c, out, out_count, status)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: c
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int64_t), intent(inout) :: out_count
    type(rm_status), intent(out) :: status
    type(c_detail) :: detail
    integer(c_size_t) :: c_out_count
    if (n < 0) then
      call set_range(status, 'n')
      return
    end if
    c_out_count = 0
    status%code = c_pell_general_f32(int(n, c_int64_t), c, out, &
      size(out, kind=c_size_t) / 2_c_size_t, c_out_count, detail)
    call fill(status, detail)
    if (any(out < 0)) call set_range(status, 'out')
    if (status%code == 0) then
      if (c_out_count < 0) then
        call set_range(status, 'out_count')
      else
        out_count = c_out_count
      end if
    end if
  end subroutine pell_general_f32
end module ricemath_expmath
