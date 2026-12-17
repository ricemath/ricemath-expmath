program quickstart
  use, intrinsic :: iso_fortran_env, only: int64, real64
  use ricemath_expmath
  implicit none
  integer(int64) :: p, q, x, y, coeffs(3)
  type(rm_status) :: status

  call best_rational(acos(-1.0_real64), 1000_int64, p, q, status)
  if (status%ok()) print '(a,i0,a,i0)', 'pi is near ', p, '/', q

  call find_poly(sqrt(2.0_real64), 1000_int64, 1000_int64, coeffs, status)
  if (status%ok()) print '(a,3(1x,i0))', 'sqrt(2) solves the polynomial with factors', coeffs

  call pell(61_int64, x, y, status)
  if (status%ok()) print '(a,i0,a,i0)', 'pell(61): x = ', x, ', y = ', y

  call pell(4_int64, x, y, status)
  if (.not. status%ok()) then
    print '(5a)', 'error: ', status%kind_name(), ' (', trim(status%field), ')'
  end if
end program quickstart
