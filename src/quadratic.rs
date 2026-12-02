//! Exact continued fractions of quadratic irrationals and positive and negative Pell solutions.
//! Square-root expansions omit the integer part; general expansions include it.
//! Complete quotients use exact integer arithmetic; Pell convergents are checked against `u64`.

use crate::error::{Error, invalid, no_value};

/// The periodic continued fraction `sqrt(n) = [a0; a1, a2, ...]`.
///
/// # Usage
/// Returns `(a0, period)` for every `u64`. Writes at most one period, excluding `a0`.
/// Empty and short slices still return the full period; unused slots remain unchanged.
/// Squares, including zero, have period zero and leave the slice unchanged.
///
/// # Examples
/// ```
/// use ricemath_expmath::sqrt_cf;
/// let mut terms = [0; 4];
/// assert_eq!(sqrt_cf(7, &mut terms), (2, 4));
/// assert_eq!(terms, [1, 1, 1, 4]);
/// ```
///
/// # See also
/// [`pell`] gives the Pell solution; [`quadratic_cf`] accepts general quadratic irrationals.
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

/// The fundamental positive integer solution `(x, y)` of `x^2 - n*y^2 = 1`.
///
/// # Usage
/// Uses the convergent preceding the final term of one square-root period when even,
/// or two periods when odd. Check residuals in `u128` to avoid `u64` overflow.
///
/// # Errors
/// Squares give [`Error::InvalidInput`] named `"n"`; overflow gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_expmath::pell;
/// assert_eq!(pell(61), Ok((1_766_319_049, 226_153_980)));
/// ```
///
/// # See also
/// [`sqrt_cf`] gives the period; [`pell_negative`] solves the negative equation.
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
        if p > u128::from(u64::MAX) || q > u128::from(u64::MAX) {
            return Err(no_value("the solution is outside u64"));
        }
        (p2, q2, p1, q1) = (p1, q1, p, q);
        state = next;
    }
    Ok((
        u64::try_from(p1).map_err(|_| no_value("x is outside u64"))?,
        u64::try_from(q1).map_err(|_| no_value("y is outside u64"))?,
    ))
}

/// Expand `(p + sqrt(d)) / q`, returning `(preperiod, period)`.
///
/// Writes one preperiod and one period, truncated to the slice length; unused slots
/// are unchanged. The lengths are computed even for an empty slice. Exact `i128`
/// complete quotients and Floyd cycle detection require no allocation.
///
/// # Usage
/// Use for signed quadratic irrationals with `d <= 2^40`, `|p|, |q| <= 2^20`,
/// and `q` dividing `d - p*p`. The slice includes the integer part `a_0`.
///
/// # Errors
/// Checks, in order: nonsquare `d <= 2^40` (name `"d"`), nonzero bounded
/// `q` (`"q"`), bounded `p` (`"p"`), then divisibility (`"q"`).
/// Violations give [`Error::InvalidInput`].
///
/// # Examples
/// ```
/// use ricemath_expmath::quadratic::quadratic_cf;
/// let mut terms = [0; 2];
/// assert_eq!(quadratic_cf(0, 1, 2, &mut terms), Ok((1, 1)));
/// assert_eq!(terms, [1, 2]);
/// ```
///
/// # See also
/// [`sqrt_cf`] expands square roots over the full `u64` range.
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

/// The fundamental positive solution of `x^2 - n*y^2 = -1`.
///
/// # Usage
/// Use for a nonsquare `u64`. An odd square-root period gives the convergent
/// preceding its final term; an even period has no negative Pell solution.
///
/// # Errors
/// Squares give [`Error::InvalidInput`] named `"n"`. An even period or a
/// solution outside `u64` gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_expmath::quadratic::pell_negative;
/// assert_eq!(pell_negative(2), Ok((1, 1)));
/// ```
///
/// # See also
/// [`pell`] solves the positive equation; [`pell_nth`] gives its powers.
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

/// The `k`-th positive Pell solution, `(x1 + y1 sqrt(n))^k`.
///
/// # Usage
/// Use for a nonsquare `u64` and `k >= 1`. Multiplies the fundamental solution
/// with exact checked `u128` arithmetic, stopping when a component exceeds `u64`.
///
/// # Errors
/// Squares give [`Error::InvalidInput`] named `"n"`, then zero `k` gives
/// `"k"`. An unrepresentable fundamental solution or power gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_expmath::quadratic::pell_nth;
/// assert_eq!(pell_nth(2, 2), Ok((17, 12)));
/// ```
///
/// # See also
/// [`pell`] gives the fundamental solution; [`pell_negative`] solves the negative equation.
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
        if nx > u128::from(u64::MAX) || ny > u128::from(u64::MAX) {
            return Err(no_value("a Pell power is outside u64"));
        }
        (x, y) = (nx, ny);
    }
    Ok((
        u64::try_from(x).map_err(|_| no_value("x is outside u64"))?,
        u64::try_from(y).map_err(|_| no_value("y is outside u64"))?,
    ))
}
