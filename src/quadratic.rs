//! Exact continued fractions of quadratic irrationals and positive and negative Pell solutions.
//! Square-root expansions omit the integer part; general expansions include it.
//! Complete quotients use exact integer arithmetic; Pell convergents are checked against `u64`.

use crate::error::{Error, invalid, no_value};

/// Gives the continued fraction of the square root of a whole number. The terms repeat after a
/// while. Use it to see the pattern of a square root, or as the first step to solve a Pell
/// equation.
///
/// The periodic continued fraction `sqrt(n) = [a0; a1, a2, ...]`.
/// # Usage
/// Returns `(a0, period)` for every `u64`. Writes at most one period, excluding `a0`.
/// Empty and short slices still return the full period; unused slots remain unchanged.
/// Squares, including zero, have period zero and leave the slice unchanged.
/// # Examples
/// ```
/// use ricemath_expmath::sqrt_cf;
/// let mut terms = [0; 4];
/// assert_eq!(sqrt_cf(7, &mut terms), (2, 4));
/// assert_eq!(terms, [1, 1, 1, 4]);
/// ```
/// # How it fits
/// [`pell`] uses the same expansion to solve its equation. [`quadratic_cf`] handles the more
/// general numbers (p + square root of d) / q, with smaller limits. Method: [Periodic continued
/// fraction](https://en.wikipedia.org/wiki/Periodic_continued_fraction).
/// # See also
/// [`pell`] gives the Pell solution; [`quadratic_cf`] accepts general quadratic irrationals.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/quadratic.md#sqrt_cf`
pub fn sqrt_cf(n: u64, terms: &mut [u64]) -> (u64, usize) {
    let a0 = n.isqrt();
    if a0 * a0 == n {
        return (a0, 0);
    }
    let (n, root) = (u128::from(n), u128::from(a0));
    let (mut m, mut d, mut a) = (0_u128, 1_u128, root);
    let mut period = 0;
    loop {
        m = d * a - m;
        d = (n - m * m) / d;
        a = (root + m) / d;
        // Every term is at most 2*a0, so the conversion always succeeds.
        if let (Some(slot), Ok(term)) = (terms.get_mut(period), u64::try_from(a)) {
            *slot = term;
        }
        period += 1;
        if a == 2 * root {
            return (a0, period);
        }
    }
}

/// Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n
/// times y times y equal to 1. Use it when you need whole-number solutions of this equation.
///
/// The fundamental positive integer solution `(x, y)` of `x^2 - n*y^2 = 1`.
/// # Usage
/// Uses the convergent preceding the final term of one square-root period when even,
/// or two periods when odd. Check residuals in `u128` to avoid `u64` overflow.
/// # Errors
/// Squares give [`Error::InvalidInput`] named `"n"`; overflow gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_expmath::pell;
/// assert_eq!(pell(61), Ok((1_766_319_049, 226_153_980)));
/// ```
/// # How it fits
/// [`sqrt_cf`] shows the repeat that this function uses. [`pell_nth`] gives later solutions.
/// [`pell_negative`] solves the same equation with -1 on the right. [`pell_general`] solves it with
/// other numbers on the right. Method: [Pell's
/// equation](https://en.wikipedia.org/wiki/Pell%27s_equation).
/// # See also
/// [`sqrt_cf`] gives the period; [`pell_negative`] solves the negative equation.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/quadratic.md#pell`
pub fn pell(n: u64) -> Result<(u64, u64), Error> {
    let a0 = n.isqrt();
    if a0 * a0 == n {
        return Err(invalid("n", "must not be a perfect square"));
    }
    let (_, period) = sqrt_cf(n, &mut []);
    let count = if period % 2 == 0 { period } else { 2 * period };
    pell_convergent(n, count)
}

// Shared checked convergent for one or two square-root periods.
fn pell_convergent(n: u64, count: usize) -> Result<(u64, u64), Error> {
    let (d, root) = (i128::from(n), i128::from(n.isqrt()));
    let mut state = (0, 1);
    let (mut p2, mut q2, mut p1, mut q1) = (0_u128, 1_u128, 1_u128, 0_u128);
    for _ in 0..count {
        let (a, next) = quadratic_step(state, d, root);
        let a = u128::try_from(a).map_err(|_| no_value("negative term"))?;
        let p = a.checked_mul(p1).and_then(|v| v.checked_add(p2));
        let q = a.checked_mul(q1).and_then(|v| v.checked_add(q2));
        let (Some(p), Some(q)) = (p, q) else {
            return Err(no_value("a convergent is outside u128"));
        };
        let (x, y) = pell_pair(p, q)?;
        (p2, q2, p1, q1) = (p1, q1, u128::from(x), u128::from(y));
        state = next;
    }
    pell_pair(p1, q1)
}

fn pell_pair(x: u128, y: u128) -> Result<(u64, u64), Error> {
    Ok((
        u64::try_from(x).map_err(|_| no_value("x is outside u64"))?,
        u64::try_from(y).map_err(|_| no_value("y is outside u64"))?,
    ))
}

/// Writes a number of the form (p plus the square root of d) divided by q as a continued fraction.
/// It gives the first terms and the part that repeats.
///
/// Expand `(p + sqrt(d)) / q`, returning `(preperiod, period)`.
/// # Usage
/// Writes one preperiod and period including `a_0`, truncated to the slice length.
/// Unused slots stay unchanged. Even an empty slice returns both full lengths.
/// Uses exact `i128` complete quotients and Floyd cycle detection without allocation.
/// # Errors
/// Checks, in order: nonsquare `d <= 2^40` (`"d"`), nonzero `|q| <= 2^20`
/// (`"q"`), `|p| <= 2^20` (`"p"`), then `q` dividing `d - p*p` (`"q"`).
/// Violations give [`Error::InvalidInput`].
/// # Examples
/// ```
/// use ricemath_expmath::quadratic::quadratic_cf;
/// let mut terms = [0; 2];
/// assert_eq!(quadratic_cf(0, 1, 2, &mut terms), Ok((1, 1)));
/// assert_eq!(terms, [1, 2]);
/// ```
/// # How it fits
/// [`sqrt_cf`] is the special case with p = 0 and q = 1, and it covers all of `u64`. [`pell`] uses
/// the same kind of expansion. Method: [Quadratic irrational
/// number](https://en.wikipedia.org/wiki/Quadratic_irrational_number).
/// # See also
/// [`sqrt_cf`] expands square roots over the full `u64` range.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/quadratic.md#quadratic_cf`
pub fn quadratic_cf(p: i64, q: i64, d: u64, terms: &mut [i64]) -> Result<(usize, usize), Error> {
    let s = d.isqrt();
    if s * s == d || d > 1 << 40 {
        return Err(invalid("d", "must be nonsquare and at most 2^40"));
    }
    if q == 0 || q.unsigned_abs() > 1 << 20 {
        return Err(invalid("q", "must be nonzero with magnitude at most 2^20"));
    }
    if p.unsigned_abs() > 1 << 20 {
        return Err(invalid("p", "must have magnitude at most 2^20"));
    }
    let (p, q, d, s) = (i128::from(p), i128::from(q), i128::from(d), i128::from(s));
    if (d - p * p) % q != 0 {
        return Err(invalid("q", "must divide d - p*p"));
    }
    let start = (p, q);
    let next = |state| quadratic_step(state, d, s).1;
    let (mut slow, mut fast) = (next(start), next(next(start)));
    while slow != fast {
        slow = next(slow);
        fast = next(next(fast));
    }
    let mut preperiod = 0;
    slow = start;
    while slow != fast {
        slow = next(slow);
        fast = next(fast);
        preperiod += 1;
    }
    let mut period = 1;
    fast = next(slow);
    while slow != fast {
        fast = next(fast);
        period += 1;
    }
    let mut state = start;
    for slot in terms.iter_mut().take(preperiod + period) {
        let (a, next_state) = quadratic_step(state, d, s);
        *slot = i64::try_from(a).map_err(|_| no_value("a term is outside i64"))?;
        state = next_state;
    }
    Ok((preperiod, period))
}

// For negative Q the irrational remainder lowers the quotient; adding one to
// the integer numerator implements its floor, including exact divisibility.
fn quadratic_step((p, q): (i128, i128), d: i128, s: i128) -> (i128, (i128, i128)) {
    let numerator = p + s + i128::from(q < 0);
    let a = if q > 0 {
        numerator.div_euclid(q)
    } else {
        (-numerator).div_euclid(-q)
    };
    let p = a * q - p;
    (a, (p, (d - p * p) / q))
}

/// Finds the smallest positive whole-number solution of x times x minus n times y times y equal to
/// minus 1. Some values of n have no solution.
///
/// The fundamental positive solution of `x^2 - n*y^2 = -1`.
/// # Usage
/// An odd square-root period gives the convergent preceding its final term.
/// # Errors
/// Squares give [`Error::InvalidInput`] named `"n"`. An even period or a
/// solution outside `u64` gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_expmath::quadratic::pell_negative;
/// assert_eq!(pell_negative(2), Ok((1, 1)));
/// ```
/// # How it fits
/// [`pell`] solves the equation with +1 on the right. [`pell_nth`] gives later solutions of the +1
/// equation. [`sqrt_cf`] shows the repeat. Method: [Pell's
/// equation](https://en.wikipedia.org/wiki/Pell%27s_equation).
/// # See also
/// [`pell`] solves the positive equation; [`pell_nth`] gives its powers.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/quadratic.md#pell_negative`
pub fn pell_negative(n: u64) -> Result<(u64, u64), Error> {
    let root = n.isqrt();
    if root * root == n {
        return Err(invalid("n", "must not be a perfect square"));
    }
    let (_, period) = sqrt_cf(n, &mut []);
    if period % 2 == 0 {
        return Err(no_value("an even period has no negative Pell solution"));
    }
    pell_convergent(n, period)
}

/// Finds a later positive Pell solution. Use k to choose which power of the smallest solution you
/// need.
///
/// The `k`-th positive Pell solution, `(x1 + y1 sqrt(n))^k`.
/// # Usage
/// Multiplies the fundamental solution using checked `u128`; stops above `u64`.
/// # Errors
/// Squares give [`Error::InvalidInput`] named `"n"`, then zero `k` gives
/// `"k"`. An unrepresentable fundamental solution or power gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_expmath::quadratic::pell_nth;
/// assert_eq!(pell_nth(2, 2), Ok((17, 12)));
/// ```
/// # How it fits
/// [`pell`] gives the smallest solution, which is the case k = 1. [`pell_negative`] and
/// [`pell_general`] solve other right-hand sides. Method: [Exponentiation by
/// squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring).
/// # See also
/// [`pell`] gives the fundamental solution; [`pell_negative`] solves the negative equation.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/quadratic.md#pell_nth`
pub fn pell_nth(n: u64, k: u32) -> Result<(u64, u64), Error> {
    if n.isqrt().pow(2) == n {
        return Err(invalid("n", "must not be a perfect square"));
    }
    if k == 0 {
        return Err(invalid("k", "must be positive"));
    }
    let (x1, y1) = pell(n)?;
    let (x1, y1, n) = (u128::from(x1), u128::from(y1), u128::from(n));
    let (mut x, mut y) = (1_u128, 0_u128);
    for _ in 0..k {
        let nx = n
            .checked_mul(y1)
            .and_then(|v| v.checked_mul(y))
            .and_then(|v| x1.checked_mul(x).and_then(|w| v.checked_add(w)));
        let ny = x1
            .checked_mul(y)
            .and_then(|v| y1.checked_mul(x).and_then(|w| v.checked_add(w)));
        let (Some(nx), Some(ny)) = (nx, ny) else {
            return Err(no_value("a Pell power is outside u128"));
        };
        let (px, py) = pell_pair(nx, ny)?;
        (x, y) = (u128::from(px), u128::from(py));
    }
    pell_pair(x, y)
}

/// Finds primitive representatives for x times x minus n times y times y equal to c. Primitive
/// means that x and y have no common factor above 1.
///
/// Primitive positive solutions of `x^2 - n*y^2 = c` up to the fundamental Pell denominator.
/// # Usage
/// Requires nonsquare `n >= 2` and `0 < c*c < n`. Returns the full solution count,
/// writing the prefix that fits in `out`, by increasing `y`; unused slots stay unchanged.
/// Each pair has `x, y >= 1` and coprime coordinates. Enumerates the convergents
/// through [`pell`], using one period when even and two when odd.
/// # Errors
/// Checks `"n"` first, then `"c"`, returning [`Error::InvalidInput`]. A fundamental
/// Pell solution outside `u64` gives [`Error::NoValue`], even for an empty output.
/// # Examples
/// ```
/// use ricemath_expmath::quadratic::pell_general;
/// let mut pairs = [(0, 0); 2];
/// assert_eq!(pell_general(13, -3, &mut pairs), Ok(2));
/// assert_eq!(pairs, [(7, 2), (137, 38)]);
/// ```
/// # How it fits
/// [`pell_general_next`] moves a solution on to the next one of its class. [`pell_negative`] is the
/// case c = -1. [`pell`] is the case c = 1. Method: [Pell's
/// equation](https://en.wikipedia.org/wiki/Pell%27s_equation).
/// # See also
/// [`pell_general_next`] advances a solution class; [`pell_negative`] solves `c = -1`.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/quadratic.md#pell_general`
pub fn pell_general(n: u64, c: i64, out: &mut [(u64, u64)]) -> Result<usize, Error> {
    check_general_n(n)?;
    let magnitude = u128::from(c.unsigned_abs());
    if c == 0 || magnitude * magnitude >= u128::from(n) {
        return Err(invalid("c", "requires 0 < c*c < n"));
    }
    let fundamental = pell(n)?;
    let (d, root) = (i128::from(n), i128::from(n.isqrt()));
    let mut state = (0, 1);
    let (mut p2, mut q2, mut p1, mut q1) = (0_u128, 1_u128, 1_u128, 0_u128);
    let mut count = 0;
    loop {
        let (a, next) = quadratic_step(state, d, root);
        let a = u128::try_from(a).map_err(|_| no_value("negative term"))?;
        // All convergents are bounded by the already checked fundamental pair.
        let (p, q) = (a * p1 + p2, a * q1 + q2);
        let pair = pell_pair(p, q)?;
        let pp = p.checked_mul(p);
        let nqq = q.checked_mul(q).and_then(|v| v.checked_mul(u128::from(n)));
        let (Some(pp), Some(nqq)) = (pp, nqq) else {
            return Err(no_value("a residual is outside u128"));
        };
        if pp.abs_diff(nqq) == magnitude && (pp > nqq) == (c > 0) {
            if let Some(slot) = out.get_mut(count) {
                *slot = pair;
            }
            count += 1;
        }
        if pair == fundamental {
            return Ok(count);
        }
        (p2, q2, p1, q1) = (p1, q1, p, q);
        state = next;
    }
}

/// Advances one solution of a generalized Pell equation to the next solution in its class. The new
/// solution has the same value of x times x minus n times y times y.
///
/// Multiply `(x + y sqrt(n))` by the fundamental positive Pell unit.
/// # Usage
/// Returns `(x*x1 + n*y*y1, x*y1 + y*x1)` where `(x1, y1) = pell(n)`.
/// For a positive solution of a generalized Pell equation this gives the next
/// solution of its class, with the same residual and a larger denominator.
/// The input residual and primitivity are not checked; `x = 0` is accepted.
/// # Errors
/// Checks nonsquare `n >= 2` (`"n"`), then `y > 0` (`"y"`), giving
/// [`Error::InvalidInput`]. A fundamental solution or result outside `u64`
/// gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_expmath::quadratic::pell_general_next;
/// assert_eq!(pell_general_next(2, 1, 1), Ok((7, 5)));
/// ```
/// # How it fits
/// [`pell_general`] gives the first pairs of each class. [`pell_nth`] does the same step for the
/// plain equation. Method: [Pell's equation](https://en.wikipedia.org/wiki/Pell%27s_equation).
/// # See also
/// [`pell_general`] lists primitive representatives; [`pell_nth`] gives Pell powers.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/quadratic.md#pell_general_next`
pub fn pell_general_next(n: u64, x: u64, y: u64) -> Result<(u64, u64), Error> {
    check_general_n(n)?;
    if y == 0 {
        return Err(invalid("y", "must be positive"));
    }
    let (x1, y1) = pell(n)?;
    let (x, y, x1, y1) = (u128::from(x), u128::from(y), u128::from(x1), u128::from(y1));
    let nx = u128::from(n)
        .checked_mul(y)
        .and_then(|v| v.checked_mul(y1))
        .and_then(|v| x.checked_mul(x1).and_then(|w| v.checked_add(w)));
    let ny = x
        .checked_mul(y1)
        .and_then(|v| y.checked_mul(x1).and_then(|w| v.checked_add(w)));
    match (nx, ny) {
        (Some(nx), Some(ny)) => pell_pair(nx, ny),
        _ => Err(no_value("a generalized Pell successor is outside u128")),
    }
}

fn check_general_n(n: u64) -> Result<(), Error> {
    if n < 2 || n.isqrt().pow(2) == n {
        return Err(invalid("n", "must be nonsquare and at least two"));
    }
    Ok(())
}
