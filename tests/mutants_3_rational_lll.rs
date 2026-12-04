//! Boundary regressions for rational, lattice and quadratic mutations.
use ricemath_expmath::lll::integer_kernel;
use ricemath_expmath::quadratic::quadratic_cf;
use ricemath_expmath::rational::{farey_neighbors, simplest_between};
use ricemath_expmath::{Error, best_rational, pslq};

#[test]
fn farey_closed_magnitude_and_order_limits() {
    let limit = 1_i64 << 31;
    for p in [-limit, limit] {
        assert_eq!(farey_neighbors(p, 1, 1), Ok(((p - 1, 1), (p + 1, 1))));
    }
    for p in [limit + 1, -limit - 1] {
        assert!(matches!(
            farey_neighbors(p, 1, 1),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    let n = 1_u32 << 31;
    assert_eq!(farey_neighbors(0, 1, n), Ok(((-1, n), (1, n))));
}

#[test]
fn open_interval_accepts_endpoint_magnitude_limit() {
    let limit = 1_i64 << 31;
    assert_eq!(
        simplest_between(limit, 1, limit, 1),
        simplest_between(1, 1, 1, 1)
    );
    assert_eq!(simplest_between(limit, 2, limit, 1), Ok((limit / 2 + 1, 1)));
    assert_eq!(
        simplest_between(-limit, 1, -limit, 2),
        Ok((-limit / 2 - 1, 1))
    );
    assert!(matches!(
        simplest_between(0, 1, limit + 1, 1),
        Err(Error::InvalidInput { name: "p2", .. })
    ));
    assert!(matches!(
        simplest_between(-limit - 1, 1, 0, 1),
        Err(Error::InvalidInput { name: "p1", .. })
    ));
}

#[test]
fn rational_equal_distance_prefers_smaller_numerator() {
    assert_eq!(best_rational(-0.5_f64, 1), Ok((-1, 1)));
    assert_eq!(best_rational(0.5_f64, 1), Ok((0, 1)));
}

#[test]
fn kernel_shape_limit_and_output_square() {
    let mut out = [99; 49];
    assert_eq!(integer_kernel(&[0; 7], 7, &mut out), Ok(7));
    for (r, row) in out.chunks_exact(7).enumerate() {
        for (c, &v) in row.iter().enumerate() {
            assert_eq!(v, i64::from(r == c));
        }
    }
    let mut short = [99; 8];
    assert!(matches!(
        integer_kernel(&[0; 3], 3, &mut short),
        Err(Error::InvalidInput { name: "kernel", .. })
    ));
    assert_eq!(short, [99; 8]);
    assert!(matches!(
        integer_kernel(&[0; 8], 8, &mut out),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

#[test]
fn quadratic_numerator_limit_is_inclusive() {
    let mut terms = [0; 2];
    assert_eq!(quadratic_cf(1 << 20, 1, 2, &mut terms), Ok((1, 1)));
    assert_eq!(terms, [(1 << 20) + 1, 2]);
    assert_eq!(quadratic_cf(-(1 << 20), 1, 2, &mut terms), Ok((1, 1)));
    assert_eq!(terms, [-(1 << 20) + 1, 2]);
}

#[test]
fn open_interval_selects_integer_nearest_zero() {
    assert_eq!(simplest_between(-2, 1, 1, 2), Ok((0, 1)));
    assert_eq!(simplest_between(0, 1, 3, 1), Ok((1, 1)));
}

#[test]
fn pslq_norm_bound_equality_uses_iteration_limit() {
    let mut relation = [0; 2];
    assert_eq!(
        pslq(&[1.0, libm::sqrt(7.0)], 2, 1, &mut relation),
        Err(Error::NoValue {
            reason: "iteration limit reached"
        })
    );
}
