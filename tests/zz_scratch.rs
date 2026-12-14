//! scratch
#[test]
fn readme_example_quick_start_error() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::{Error, pell};

    match pell(49) {
        Ok((x, y)) => println!("{x} {y}"),
        Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),
        Err(error) => println!("{error}"),
    }
    std::fs::write("/tmp/exm2_f756/out/quick_start_error.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_cf_terms() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::cf_terms;

    let mut terms = [0_i64; 4];
    let (count, complete) = cf_terms(core::f64::consts::PI, &mut terms)?;
    println!("{count} {complete} {terms:?}");
    std::fs::write("/tmp/exm2_f756/out/cf_terms.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_convergents() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::convergents;

    let terms = [3_i64, 7, 15, 1];
    let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
    convergents(&terms, &mut p, &mut q)?;
    println!("{p:?} {q:?}");
    std::fs::write("/tmp/exm2_f756/out/convergents.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_cf_value() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::cf_value;

    let value: f64 = cf_value(&[3, 7, 15, 1])?;
    println!("{value}");
    std::fs::write("/tmp/exm2_f756/out/cf_value.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_best_rational() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::best_rational;

    let (num, den) = best_rational(core::f64::consts::PI, 100)?;
    println!("{num}/{den}");
    std::fs::write("/tmp/exm2_f756/out/best_rational.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_rational_within() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::rational_within;

    let (num, den) = rational_within(0.3333_f64, 0.001)?;
    println!("{num}/{den}");
    std::fs::write("/tmp/exm2_f756/out/rational_within.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_sqrt_cf() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::sqrt_cf;

    let mut terms = [0_u64; 8];
    let (first, period) = sqrt_cf(23, &mut terms);
    println!("{first} {period} {:?}", &terms[..period]);
    std::fs::write("/tmp/exm2_f756/out/sqrt_cf.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_pell() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::pell;

    let (x, y) = pell(61)?;
    println!("{x} {y}");
    std::fs::write("/tmp/exm2_f756/out/pell.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_pade() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::pade;

    // The series of exp(x): 1 + x + x^2/2 + x^3/6 + x^4/24.
    let c = [1.0_f64, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0];
    let (mut num, mut den, mut work) = ([0.0_f64; 3], [0.0_f64; 3], [0.0_f64; 6]);
    pade(&c, &mut num, &mut den, &mut work)?;
    println!("{num:?} {den:?}");
    std::fs::write("/tmp/exm2_f756/out/pade.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_pade_eval() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::pade_eval;

    // (1 + 2x) / (1 + x) at x = 3.
    let value = pade_eval(&[1.0_f64, 2.0], &[1.0, 1.0], 3.0)?;
    println!("{value}");
    std::fs::write("/tmp/exm2_f756/out/pade_eval.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_pslq() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::pslq;

    // ln 2 + ln 3 - ln 6 = 0.
    let x = [2.0_f64.ln(), 3.0_f64.ln(), 6.0_f64.ln()];
    let mut rel = [0_i64; 3];
    let steps = pslq(&x, 100, 1000, &mut rel)?;
    println!("{rel:?} after {steps} steps");
    std::fs::write("/tmp/exm2_f756/out/pslq.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_lll_reduce() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::lll_reduce;

    let mut basis = [1_i64, 1, 1, -1, 0, 2, 3, 5, 6];
    let swaps = lll_reduce(&mut basis, 3)?;
    println!("{swaps} swaps, {basis:?}");
    std::fs::write("/tmp/exm2_f756/out/lll_reduce.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_constant() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::{Constant, constant};

    let a: f64 = constant(Constant::Pi);
    let b = constant::<f32>(Constant::Pi);
    println!("{a} {b}");
    std::fs::write("/tmp/exm2_f756/out/constant.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_constant_dd() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::{Constant, constant_dd};

    let (hi, lo) = constant_dd(Constant::Pi);
    println!("{hi} {lo:e}");
    std::fs::write("/tmp/exm2_f756/out/constant_dd.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_find_poly() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::find_poly;

    let mut coeffs = [0_i64; 3];
    find_poly(2.0_f64.sqrt(), 100, 1000, &mut coeffs)?;
    println!("{coeffs:?}");
    std::fs::write("/tmp/exm2_f756/out/find_poly.txt", &out)?;
    Ok(())
}
#[test]
fn readme_example_identify_linear() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }
    use ricemath_expmath::identify_linear;

    let pi = core::f64::consts::PI;
    let mut coeffs = [0_i64; 3];
    // Is x = 0.5 + 2 pi a mix of 1 and pi?
    identify_linear(0.5 + 2.0 * pi, &[1.0, pi], 100, 1000, &mut coeffs)?;
    println!("{coeffs:?}");
    std::fs::write("/tmp/exm2_f756/out/identify_linear.txt", &out)?;
    Ok(())
}
