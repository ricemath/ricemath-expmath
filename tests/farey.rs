//! Farey neighbor and simplest-between behavior.

use ricemath_expmath::Error;
use ricemath_expmath::rational::{farey_neighbors, simplest_between};

#[test]
fn farey_basic_and_properties() {
    for (p, q, n) in [(2, 5, 5), (2, 5, 10), (-2, 5, 8), (0, 1, 20), (1, 1, 1)] {
        let ((a,b),(c,d)) = farey_neighbors(p,q,n).unwrap();
        eprintln!("p={p} q={q} n={n} neighbors={a}/{b},{c}/{d}");
        assert_eq!(i128::from(p)*i128::from(b)-i128::from(q)*i128::from(a), 1);
        assert_eq!(i128::from(q)*i128::from(c)-i128::from(p)*i128::from(d), 1);
        assert!(b + q > n && d + q > n);
        assert_eq!(simplest_between(a,b,c,d), Ok((p,q)));
    }
}

#[test]
fn simplest_interval_and_symmetry() {
    assert_eq!(simplest_between(1,3,1,2), Ok((2,5)));
    assert_eq!(simplest_between(-1,3,1,4), Ok((0,1)));
    assert_eq!(simplest_between(3,2,2,1), Ok((2,1)));
    assert_eq!(simplest_between(1,3,2,3), Ok((1,2)));
    let value = simplest_between(2,7,1,2).unwrap();
    assert_eq!(simplest_between(-1,2,-2,7), Ok((-value.0,value.1)));
}

#[test]
fn invalid_argument_order() {
    assert!(matches!(farey_neighbors(0,0,0), Err(Error::InvalidInput{name:"q",..})));
    assert!(matches!(farey_neighbors(2,4,4), Err(Error::InvalidInput{name:"p",..})));
    assert!(matches!(farey_neighbors(1,2,1), Err(Error::InvalidInput{name:"n",..})));
    assert!(matches!(simplest_between(1,0,2,0), Err(Error::InvalidInput{name:"q1",..})));
    assert!(matches!(simplest_between(1,2,2,0), Err(Error::InvalidInput{name:"q2",..})));
    assert!(matches!(simplest_between(i64::MAX,2,2,1), Err(Error::InvalidInput{name:"p1",..})));
    assert!(matches!(simplest_between(2,1,1,1), Err(Error::InvalidInput{name:"p2",..})));
}
