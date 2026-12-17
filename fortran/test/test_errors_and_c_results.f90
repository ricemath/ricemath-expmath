! Rejected input gives a status and the program goes on; the functions that the
! fixtures do not hold are checked against results of the C library.
program test_errors_and_c_results
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_expmath
  implicit none
  integer, parameter :: dp = c_double, sp = c_float, i8 = c_int64_t
  type(rm_status) :: st
  integer :: failures

  failures = 0
  call rejected_input()
  call pell_family()
  call fractions()
  call series()
  call matrices()
  call single_precision()
  if (failures > 0) then
    print '(i0,a)', failures, ' checks failed'
    error stop 1
  end if
  print '(a)', 'errors and C results: ok'

contains

  subroutine check(good, what)
    logical, intent(in) :: good
    character(len=*), intent(in) :: what
    if (good) return
    failures = failures + 1
    print '(a)', 'failed: '//what//' (field '//trim(st%field)//')'
  end subroutine check

  subroutine refused(kind, field, what)
    integer, intent(in) :: kind
    character(len=*), intent(in) :: field, what
    call check(.not. st%ok() .and. st%kind == kind .and. st%field == field, what)
  end subroutine refused

  subroutine rejected_input()
    integer(i8) :: terms(5), none(0), p, q, x, y, n
    logical :: done
    real(dp) :: v
    n = 7
    call cf_terms(ieee_value(1.0_dp, ieee_quiet_nan), terms, n, done, st)
    call refused(rm_invalid_input, 'x', 'cf_terms nan')
    call check(st%kind_name() == 'invalid_input', 'kind name')
    call check(n == 7, 'an error leaves single outputs alone')
    call cf_terms(1.5_dp, none, n, done, st)
    call refused(rm_invalid_input, 'terms', 'cf_terms empty buffer')
    v = 0
    call cf_value(none, v, st)
    call refused(rm_invalid_input, 'terms', 'cf_value empty')
    call pell(4_i8, x, y, st)
    call refused(rm_invalid_input, 'n', 'pell of a square')
    call pell(991_i8, x, y, st)
    call check(st%kind == rm_no_value, 'pell too large')
    call pell(-2_i8, x, y, st)
    call refused(rm_invalid_input, 'n', 'pell negative n')
    call best_rational(1.5_dp, -1_i8, p, q, st)
    call refused(rm_invalid_input, 'max_den', 'negative max_den')
    call best_rational(1.5_dp, 4294967297_i8, p, q, st)
    call refused(rm_invalid_input, 'max_den', 'max_den above 32 bits')
    call best_rational(1.5_dp, 4294967295_i8, p, q, st)
    call refused(rm_invalid_input, 'max_den', 'max_den above 2^31')
    call constant(99_c_int32_t, v, st)
    call check(.not. st%ok(), 'unknown constant')
    call pell(2_i8, x, y, st)
    call check(st%ok() .and. x == 3 .and. y == 2 .and. st%field == '', 'status is cleared')
  end subroutine rejected_input

  subroutine pell_family()
    integer(i8) :: x, y, x2, y2, pairs(8), count
    call pell_negative(2_i8, x, y, st)
    call check(st%ok() .and. x == 1 .and. y == 1, 'pell_negative')
    call pell_negative_f32(5_i8, x, y, st)
    call check(st%ok() .and. x == 2 .and. y == 1, 'pell_negative_f32')
    call pell_nth(2_i8, 2_i8, x, y, st)
    call check(st%ok() .and. x == 17 .and. y == 12, 'pell_nth')
    call pell_nth_f32(2_i8, 1_i8, x, y, st)
    call check(st%ok() .and. x == 3 .and. y == 2, 'pell_nth_f32')
    call pell_general_next(2_i8, 3_i8, 2_i8, x, y, st)
    call check(st%ok() .and. x == 17 .and. y == 12, 'pell_general_next')
    call pell_general_next_f32(2_i8, 3_i8, 2_i8, x2, y2, st)
    call check(st%ok() .and. x2 == x .and. y2 == y, 'pell_general_next_f32')
    pairs = 0
    call pell_general(2_i8, 1_i8, pairs, count, st)
    call check(st%ok() .and. count >= 1, 'pell_general')
    call check(pairs(1)**2 - 2*pairs(2)**2 == 1, 'pell_general pair')
    pairs = 0
    call pell_general_f32(2_i8, -1_i8, pairs, count, st)
    call check(st%ok() .and. pairs(1)**2 - 2*pairs(2)**2 == -1, 'pell_general_f32')
  end subroutine pell_family

  subroutine fractions()
    integer(i8) :: p, q, pl, ql, pr, qr, terms(8), k, period
    call simplest_between(1_i8, 3_i8, 1_i8, 2_i8, p, q, st)
    call check(st%ok() .and. p == 2 .and. q == 5, 'simplest_between')
    call simplest_between_f32(1_i8, 3_i8, 1_i8, 2_i8, p, q, st)
    call check(st%ok() .and. p == 2 .and. q == 5, 'simplest_between_f32')
    call farey_neighbors(1_i8, 2_i8, 5_i8, pl, ql, pr, qr, st)
    call check(st%ok() .and. pl == 2 .and. ql == 5 .and. pr == 3 .and. qr == 5, 'farey_neighbors')
    call farey_neighbors_f32(1_i8, 2_i8, 5_i8, pl, ql, pr, qr, st)
    call check(st%ok() .and. pl == 2 .and. qr == 5, 'farey_neighbors_f32')
    call quadratic_cf(0_i8, 1_i8, 2_i8, terms, k, period, st)
    call check(st%ok() .and. k == 1 .and. period == 1 .and. all(terms(:2) == [1, 2]), 'quadratic_cf')
    call quadratic_cf_f32(0_i8, 1_i8, 3_i8, terms, k, period, st)
    call check(st%ok() .and. period == 2, 'quadratic_cf_f32')
    call check(len(expmath_version()) > 0, 'version')
  end subroutine fractions

  logical function near(got, want)
    real(dp), intent(in) :: got(:), want(:)
    near = all(abs(got - want) <= 1.0e-6_dp)
  end function near

  subroutine series()
    real(dp) :: d(4)
    real(sp) :: s(4)
    call series_exp([0.0_dp, 1.0_dp, 0.0_dp, 0.0_dp], d, st)
    call check(st%ok() .and. near(d, [1.0_dp, 1.0_dp, 0.5_dp, 1.0_dp/6]), 'series_exp')
    call series_exp([0.0_sp, 1.0_sp, 0.0_sp, 0.0_sp], s, st)
    call check(st%ok() .and. near(real(s, dp), [1.0_dp, 1.0_dp, 0.5_dp, 1.0_dp/6]), 'series_exp f32')
    call series_log([1.0_dp, 1.0_dp, 0.0_dp, 0.0_dp], d, st)
    call check(st%ok() .and. near(d, [0.0_dp, 1.0_dp, -0.5_dp, 1.0_dp/3]), 'series_log')
    call series_log([1.0_sp, 1.0_sp, 0.0_sp, 0.0_sp], s, st)
    call check(st%ok() .and. near(real(s, dp), [0.0_dp, 1.0_dp, -0.5_dp, 1.0_dp/3]), 'series_log f32')
    call series_reciprocal([1.0_dp, -1.0_dp, 0.0_dp, 0.0_dp], d, st)
    call check(st%ok() .and. near(d, [1.0_dp, 1.0_dp, 1.0_dp, 1.0_dp]), 'series_reciprocal')
    call series_reciprocal([1.0_sp, -1.0_sp, 0.0_sp, 0.0_sp], s, st)
    call check(st%ok() .and. near(real(s, dp), [1.0_dp, 1.0_dp, 1.0_dp, 1.0_dp]), 'series_reciprocal f32')
  end subroutine series

  ! A matrix is a list of rows, one after the other, as in C.
  subroutine matrices()
    integer(i8) :: a(4), k(4), diag(2), x(2), rank, count
    a = [2, 4, 6, 8]
    call hermite_normal_form(a, 2_i8, rank, st)
    call check(st%ok() .and. rank == 2, 'hermite_normal_form')
    a = [2, 4, 6, 8]
    call hermite_normal_form_f32(a, 2_i8, rank, st)
    call check(st%ok() .and. rank == 2, 'hermite_normal_form_f32')
    a = [2, 0, 0, 3]
    call smith_normal_form(a, 2_i8, diag, rank, st)
    call check(st%ok() .and. rank == 2 .and. all(diag == [1, 6]), 'smith_normal_form')
    a = [2, 0, 0, 3]
    call smith_normal_form_f32(a, 2_i8, diag, rank, st)
    call check(st%ok() .and. all(diag == [1, 6]), 'smith_normal_form_f32')
    call integer_kernel([1_i8, 1_i8], 2_i8, k, count, st)
    call check(st%ok() .and. count == 1 .and. k(1) + k(2) == 0, 'integer_kernel')
    call integer_kernel_f32([1_i8, 1_i8], 2_i8, k, count, st)
    call check(st%ok() .and. count == 1, 'integer_kernel_f32')
    call solve_integer([1_i8, 0_i8, 0_i8, 1_i8], 2_i8, [3_i8, 4_i8], x, st)
    call check(st%ok() .and. all(x == [3, 4]), 'solve_integer')
    call solve_integer_f32([1_i8, 0_i8, 0_i8, 1_i8], 2_i8, [3_i8, 4_i8], x, st)
    call check(st%ok() .and. all(x == [3, 4]), 'solve_integer_f32')
  end subroutine matrices

  subroutine single_precision()
    real(sp) :: v
    call constant(rm_pi, v, st)
    call check(st%ok() .and. abs(v - acos(-1.0_sp)) <= epsilon(v)*4, 'constant f32')
  end subroutine single_precision
end program test_errors_and_c_results
