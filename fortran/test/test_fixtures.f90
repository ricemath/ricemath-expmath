! Replay of the cases of the repository's test fixtures (tests/fixtures/).
! RICEMATH_FIXTURES names the fixture folder; the default is ../tests/fixtures.
program test_fixtures
  use, intrinsic :: iso_c_binding
  use ricemath_expmath
  implicit none
  integer, parameter :: dp = c_double, sp = c_float, i8 = c_int64_t

  ! The answer of the last call, in the index layout of the fixtures.
  real(dp), allocatable :: rv(:)
  integer(i8), allocatable :: iv(:)
  logical :: is_real
  type(rm_status) :: st
  integer :: failures

  failures = 0
  call replay('cases.tsv', .false., 900)
  call replay('cases_f32.tsv', .true., 800)
  if (failures > 0) then
    print '(i0,a)', failures, ' fixture rows failed'
    error stop 1
  end if

contains

  subroutine replay(name, single, at_least)
    character(len=*), intent(in) :: name
    logical, intent(in) :: single
    integer, intent(in) :: at_least
    character(len=65536) :: line
    character(len=4096) :: path
    character(len=:), allocatable :: f(:), last
    integer :: unit, ios, n, checked, skipped, length
    logical :: header, good

    call get_environment_variable('RICEMATH_FIXTURES', path, length)
    if (length == 0) path = '../tests/fixtures'
    open (newunit=unit, file=trim(path)//'/'//name, status='old', action='read')
    header = .true.
    checked = 0
    skipped = 0
    last = ''
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line == '') cycle
      if (header) then
        header = .false.
        cycle
      end if
      call split(trim(line), char(9), f)
      n = size(f)
      if (n /= 9) error stop 'fixture row without 9 columns'
      ! Fortran has no unsigned type: leave out whole numbers above 2^63 - 1.
      if (too_big(f(3)) .or. too_big(f(6))) then
        skipped = skipped + 1
        cycle
      end if
      if (trim(f(1))//' '//trim(f(2)) /= last) then
        last = trim(f(1))//' '//trim(f(2))
        call call_case(trim(f(1)), trim(f(3)), trim(f(5)), single)
      end if
      if (f(5) /= '-') then
        good = error_matches(trim(f(5)))
      else
        good = st%ok()
        if (good) good = value_matches(f, single)
      end if
      ! A pell answer above 2^63 - 1 is refused with a status (see the README).
      if (f(1) == 'pell' .and. f(5) == '-' .and. st%reason == 'out of range') then
        skipped = skipped + 1
        cycle
      end if
      checked = checked + 1
      if (.not. good) then
        failures = failures + 1
        print '(a)', name//': '//last//' index '//trim(f(4))//' error '//trim(f(5)) &
          //' got field '//trim(st%field)
      end if
    end do
    close (unit)
    print '(a,a,i0,a,i0,a)', name, ': ', checked, ' rows checked, ', skipped, ' left out'
    if (checked < at_least .or. skipped > 40) error stop 'too few fixture rows were checked'
  end subroutine replay

  subroutine split(text, separator, parts)
    character(len=*), intent(in) :: text
    character, intent(in) :: separator
    character(len=:), allocatable, intent(out) :: parts(:)
    integer :: i, k, first, n
    n = 1
    do i = 1, len(text)
      if (text(i:i) == separator) n = n + 1
    end do
    allocate (character(len=len(text)) :: parts(n))
    k = 1
    first = 1
    do i = 1, len(text)
      if (text(i:i) == separator) then
        parts(k) = text(first:i - 1)
        k = k + 1
        first = i + 1
      end if
    end do
    parts(n) = text(first:)
  end subroutine split

  logical function is_whole(text)
    character(len=*), intent(in) :: text
    is_whole = len_trim(text) > 0 .and. trim(text) /= '-' &
      .and. verify(trim(text), '-0123456789') == 0
  end function is_whole

  ! True when the list holds a whole number that int64 cannot hold.
  logical function too_big(list)
    character(len=*), intent(in) :: list
    character(len=:), allocatable :: parts(:)
    integer(i8) :: v
    integer :: i, ios
    too_big = .false.
    call split(trim(list), ',', parts)
    do i = 1, size(parts)
      if (.not. is_whole(parts(i))) cycle
      read (parts(i), *, iostat=ios) v
      if (ios /= 0) too_big = .true.
    end do
  end function too_big

  real(dp) function number(text)
    character(len=*), intent(in) :: text
    read (text, *) number
  end function number

  logical function error_matches(want)
    character(len=*), intent(in) :: want
    integer :: colon, kind
    colon = index(want, ':')
    if (colon == 0) colon = len(want) + 1
    select case (want(:colon - 1))
    case ('InvalidInput')
      kind = rm_invalid_input
    case ('NoValue')
      kind = rm_no_value
    case default
      kind = -1
    end select
    error_matches = st%kind == kind
    if (colon < len(want)) error_matches = error_matches .and. st%field == want(colon + 1:)
  end function error_matches

  logical function value_matches(f, single)
    character(len=*), intent(in) :: f(:)
    logical, intent(in) :: single
    integer :: at
    integer(i8) :: whole
    real(dp) :: got, want, scale, eps
    read (f(4), *) at
    at = at + 1
    value_matches = .false.
    if (is_real) then
      if (at > size(rv)) return
      got = rv(at)
    else
      if (at > size(iv)) return
      if (is_whole(f(6))) then
        read (f(6), *) whole
        value_matches = iv(at) == whole
        return
      end if
      got = real(iv(at), dp)
    end if
    want = number(f(6))
    scale = number(f(7))
    eps = epsilon(1.0_dp)
    if (single) eps = real(epsilon(1.0_sp), dp)
    if (scale == 0) then
      value_matches = got == want
    else
      value_matches = abs(got - want) <= number(f(8))*eps*scale
    end if
  end function value_matches

  subroutine call_case(fn, args, error, single)
    character(len=*), intent(in) :: fn, args, error
    logical, intent(in) :: single
    character(len=:), allocatable :: parts(:)
    real(dp), allocatable :: a(:)
    integer(i8), allocatable :: w(:)
    integer :: i, n, ios

    if (args == '-') then
      allocate (a(0), w(0))
    else
      call split(args, ',', parts)
      allocate (a(size(parts)), w(size(parts)))
      w = 0
      do i = 1, size(parts)
        a(i) = number(parts(i))
        if (is_whole(parts(i))) read (parts(i), *, iostat=ios) w(i)
      end do
    end if
    n = size(a)
    is_real = .false.
    if (allocated(iv)) deallocate (iv)
    if (allocated(rv)) deallocate (rv)

    select case (fn)
    case ('cf_terms')
      block
        integer(i8) :: terms(w(2)), count
        logical :: complete
        count = 0
        complete = .false.
        if (single) then
          call cf_terms(real(a(1), sp), terms, count, complete, st)
        else
          call cf_terms(a(1), terms, count, complete, st)
        end if
        iv = [count, merge(1_i8, 0_i8, complete), terms(:count)]
      end block
    case ('convergents')
      block
        integer(i8) :: p(w(1)), q(w(2))
        p = 0
        q = 0
        call convergents(w(3:), p, q, st)
        iv = [p, q]
      end block
    case ('cf_value')
      is_real = .true.
      if (single) then
        block
          real(sp) :: v
          v = 0
          call cf_value(w, v, st)
          rv = [real(v, dp)]
        end block
      else
        block
          real(dp) :: v
          v = 0
          call cf_value(w, v, st)
          rv = [v]
        end block
      end if
    case ('best_rational', 'rational_within')
      block
        integer(i8) :: p, q
        p = 0
        q = 0
        if (fn == 'best_rational') then
          if (single) then
            call best_rational(real(a(1), sp), w(2), p, q, st)
          else
            call best_rational(a(1), w(2), p, q, st)
          end if
        else if (single) then
          call rational_within(real(a(1), sp), real(a(2), sp), p, q, st)
        else
          call rational_within(a(1), a(2), p, q, st)
        end if
        iv = [p, q]
      end block
    case ('sqrt_cf')
      block
        integer(i8) :: terms(w(2)), a0, period
        a0 = 0
        period = 0
        terms = 0
        call sqrt_cf(w(1), terms, a0, period, st)
        iv = [a0, period, terms(:min(period, w(2)))]
      end block
    case ('pell')
      block
        integer(i8) :: x, y
        x = 0
        y = 0
        call pell(w(1), x, y, st)
        iv = [x, y]
      end block
    case ('pade')
      is_real = .true.
      if (single) then
        block
          real(sp) :: num(w(1) + 1), den(w(2) + 1), work(w(3))
          num = 0
          den = 0
          call pade(real(a(4:), sp), num, den, work, st)
          rv = real([num, den], dp)
        end block
      else
        block
          real(dp) :: num(w(1) + 1), den(w(2) + 1), work(w(3))
          num = 0
          den = 0
          call pade(a(4:), num, den, work, st)
          rv = [num, den]
        end block
      end if
    case ('pade_eval')
      is_real = .true.
      block
        integer :: nl, dl
        real(sp) :: v
        real(dp) :: d
        nl = int(w(1)) + 1
        dl = int(w(2)) + 1
        v = 0
        d = 0
        if (single) then
          call pade_eval(real(a(3:2 + nl), sp), real(a(3 + nl:2 + nl + dl), sp), &
            real(a(n), sp), v, st)
          d = real(v, dp)
        else
          call pade_eval(a(3:2 + nl), a(3 + nl:2 + nl + dl), a(n), d, st)
        end if
        rv = [d]
      end block
    case ('pslq')
      block
        integer(i8) :: rel(merge(n - 3, n - 2, error == 'InvalidInput:rel')), used
        rel = 0
        used = 0
        if (single) then
          call pslq(real(a(3:), sp), w(1), w(2), rel, used, st)
        else
          call pslq(a(3:), w(1), w(2), rel, used, st)
        end if
        iv = [rel, used]
      end block
    case ('lll_reduce')
      block
        integer(i8) :: basis(n - 1), swaps
        basis = w(2:)
        swaps = 0
        call lll_reduce(basis, w(1), swaps, st)
        iv = [swaps, basis]
      end block
    case ('find_poly')
      block
        integer(i8) :: coeffs(w(3) + 1)
        coeffs = 0
        if (single) then
          call find_poly(real(a(4), sp), w(1), w(2), coeffs, st)
        else
          call find_poly(a(4), w(1), w(2), coeffs, st)
        end if
        iv = coeffs
      end block
    case ('identify_linear')
      block
        integer(i8) :: coeffs(w(3))
        coeffs = 0
        if (single) then
          call identify_linear(real(a(4), sp), real(a(5:), sp), w(1), w(2), coeffs, st)
        else
          call identify_linear(a(4), a(5:), w(1), w(2), coeffs, st)
        end if
        iv = coeffs
      end block
    case ('constant')
      is_real = .true.
      if (single) then
        block
          real(sp) :: v
          v = 0
          call constant(int(w(1), c_int32_t), v, st)
          rv = [real(v, dp)]
        end block
      else
        block
          real(dp) :: v
          v = 0
          call constant(int(w(1), c_int32_t), v, st)
          rv = [v]
        end block
      end if
    case ('constant_dd')
      is_real = .true.
      block
        real(dp) :: hi, lo
        hi = 0
        lo = 0
        call constant_dd(int(w(1), c_int32_t), hi, lo, st)
        rv = [hi, lo]
      end block
    case default
      error stop 'unknown fixture function'
    end select
  end subroutine call_case
end program test_fixtures
