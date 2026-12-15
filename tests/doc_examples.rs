//! Executable README and guide examples, with checks that published blocks match their tests.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_expmath::Error> {
    use ricemath_expmath::{Error, cf_terms, convergents};

    let x = core::f64::consts::PI;
    let mut terms = [0_i64; 4];
    assert_eq!(cf_terms(x, &mut terms)?, (4, false));
    let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
    convergents(&terms, &mut p, &mut q)?;
    assert_eq!(p, [3, 22, 333, 355]);
    assert_eq!(q, [1, 7, 106, 113]);
    Ok::<(), Error>(())
}

fn indented_rust_body(body: &str) -> String {
    body.lines()
        .map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("    {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given the README, when Rust blocks are extracted, then each matches a tested body.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let bodies: Vec<_> = readme
        .split("```rust\n")
        .skip(1)
        .filter_map(|block| block.split_once("\n```").map(|(body, _)| body))
        .collect();
    let checked: Vec<_> = bodies
        .iter()
        .filter(|body| !body.starts_with("pub fn "))
        .collect();
    // Import line, two quick start programs and one example for each of the 15 functions.
    assert_eq!(checked.len(), 3 + 15);
    for body in checked {
        // The tested copy keeps the `use` line at the top of the function (lint rule).
        let (uses, code): (Vec<_>, Vec<_>) = body.lines().partition(|l| l.starts_with("use "));
        for line in &uses {
            assert!(
                source.contains(&format!("    {line}")),
                "no use line {line}"
            );
        }
        let code = code.join("\n");
        let code = code.trim_start_matches('\n');
        assert!(
            source.contains(&indented_rust_body(code)),
            "no tested copy of {body}"
        );
    }
}

#[test]
fn readme_install_import_line_compiles() {
    // Given the import line of the Install section, when it is compiled, then each name exists.
    use ricemath_expmath::{Constant, Error, cf_terms, convergents};
    let _ = (Constant::Pi, cf_terms::<f64>, convergents);
    let _: Option<Error> = None;
}

/// Returns the first output block (a text block) that follows `marker` in the README.
fn readme_output(marker: &str) -> &'static str {
    let readme = include_str!("../README.md");
    let section = readme.split(marker).nth(1).expect("section of the example");
    let (_, rest) = section.split_once("```text\n").expect("output block");
    rest.split_once("\n```").expect("end of output block").0
}

#[test]
fn readme_outputs_come_from_tested_examples() {
    // Given the README, when the example tests are counted, then each output block has one test.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    assert_eq!(readme.matches("```text\n").count(), 16);
    assert_eq!(source.matches("#[test]\nfn readme_example_").count(), 16);
}

#[test]
fn guide_rust_blocks_match_executable_examples() -> Result<(), Box<dyn core::error::Error>> {
    // Given each guide, when its Rust blocks are extracted, then each body matches its named test.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = include_str!("doc_examples.rs");
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|name| name.to_str())
            .ok_or("invalid guide name")?;
        let guide = std::fs::read_to_string(&path)?;
        let bodies: Vec<_> = guide
            .split("```rust\n")
            .skip(1)
            .filter_map(|block| block.split_once("\n```").map(|(body, _)| body))
            .collect();
        if stem != "index" {
            assert!(!bodies.is_empty(), "guide has no example: {stem}");
        }
        for (block, body) in bodies.iter().enumerate() {
            let name = format!("fn {}_block_{}()", stem.replace('-', "_"), block + 1);
            let (_, test) = source
                .split_once(&name)
                .ok_or("missing named example test")?;
            let test = test.split("\n#[test]").next().ok_or("missing test body")?;
            assert!(
                test.contains(&indented_rust_body(body)),
                "example differs from test: {name}"
            );
        }
    }
    Ok(())
}

#[test]
fn continued_fractions_and_convergents_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::{cf_terms, cf_value, convergents};
    use std::io::Write as _;

    let x = -2.75_f64; // Dimensionless; exactly representable in binary.
    let mut terms = [0_i64; 2];
    let (count, complete) = cf_terms(x, &mut terms)?;
    assert_eq!((count, complete), (2, true));
    assert_eq!(terms, [-3, 4]);
    let (mut p, mut q) = ([0_i64; 2], [0_i64; 2]);
    convergents(&terms, &mut p, &mut q)?;
    assert_eq!((p, q), ([-3, -11], [1, 4]));
    let value = cf_value::<f64>(&terms)?;
    assert_eq!(value.to_bits(), x.to_bits());
    writeln!(
        std::io::stdout(),
        "terms={terms:?}, p={p:?}, q={q:?}, value={value}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn best_rational_approximations_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::{Float, best_rational, rational_within};
    use std::io::Write as _;

    let x = core::f64::consts::PI; // Dimensionless input.
    let max_den = 1000_u32; // Denominator bound, not a physical unit.
    let tol = 0.001_f64; // Absolute, dimensionless tolerance.
    let (p, q) = best_rational(x, max_den)?;
    let (r, s) = rational_within(x, tol)?;
    assert!((1..=max_den).contains(&q));
    assert!((f64::from_i64(r) / f64::from(s) - x).abs() <= tol);
    writeln!(
        std::io::stdout(),
        "nearest={p}/{q}, within tolerance={r}/{s}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn square_root_periods_and_pell_equation_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::{pell, sqrt_cf};
    use std::io::Write as _;

    let n = 3_u64; // Dimensionless integer, not a floating square root.
    let mut terms = [0_u64; 2];
    let (a0, period) = sqrt_cf(n, &mut terms);
    assert_eq!((a0, period, terms), (1, 2, [1, 2]));
    let (x, y) = pell(n)?;
    assert_eq!((x, y), (2, 1));
    assert_eq!(
        u128::from(x).pow(2) - u128::from(n) * u128::from(y).pow(2),
        1
    );
    writeln!(
        std::io::stdout(),
        "a0={a0}, period={period}, terms={terms:?}, x={x}, y={y}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn pade_approximants_from_series_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::{pade, pade_eval};
    use std::io::Write as _;

    let c = [1.0_f64, 1.0]; // Dimensionless series 1 + x + ... .
    let (mut num, mut den) = ([0.0_f64; 1], [0.0_f64; 2]); // L = 0, M = 1.
    let mut work = [0.0_f64; 2]; // M * (M + 1) workspace entries.
    pade(&c, &mut num, &mut den, &mut work)?;
    let x = 0.5_f64; // Dimensionless evaluation point.
    let value = pade_eval(&num, &den, x)?;
    assert_eq!(value.to_bits(), 2.0_f64.to_bits());
    assert!(pade_eval(&num, &den, 1.0_f64).is_err()); // Pole of 1 / (1 - x).
    writeln!(
        std::io::stdout(),
        "num={num:?}, den={den:?}, value at {x}={value}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

const REPO_LINKS: &str = "https://github.com/ricemath/ricemath-expmath/blob/main/";

#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    // Given README and guides, when local links are followed, then every target exists in the repo.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        let parent = page.parent().ok_or("page has no parent")?;
        for suffix in text.split("](").skip(1) {
            let (link, _) = suffix.split_once(')').ok_or("unclosed Markdown link")?;
            let local = link.strip_prefix(REPO_LINKS);
            if local.is_none() && link.starts_with("https://") {
                continue;
            }
            assert!(
                local.is_some() || link.starts_with('#') || !page.ends_with("README.md"),
                "relative link in {}: {link}",
                page.display()
            );
            let target = local
                .unwrap_or(link)
                .split('#')
                .next()
                .ok_or("missing link path")?;
            let resolved = if target.is_empty() {
                page.clone()
            } else if local.is_some() {
                root.join(target)
            } else {
                parent.join(target)
            };
            let resolved = resolved.canonicalize()?;
            assert!(resolved.starts_with(&root), "link escapes repo: {link}");
        }
    }
    Ok(())
}

#[test]
fn guide_index_covers_readme_task_groups() -> Result<(), Box<dyn core::error::Error>> {
    // Given README task groups, when the index is read, then every group has a linked page and question map.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let (_, question_map) = index
        .split_once("## Which function do I need?")
        .ok_or("missing question map")?;
    let readme = include_str!("../README.md");
    for suffix in readme
        .split("](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/")
        .skip(1)
    {
        let (link, _) = suffix.split_once(')').ok_or("unclosed guide link")?;
        assert!(root.join("docs/guide").join(link).is_file());
        if link != "index.md" {
            assert!(
                index.contains(&format!("]({link})")),
                "missing group: {link}"
            );
            assert!(
                question_map.contains(&format!("]({link})")),
                "missing question mapping: {link}"
            );
        }
    }
    Ok(())
}

#[test]
fn pslq_integer_relations_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::{Float, pslq};

    let x = [
        <f64 as Float>::ln(2.0),
        <f64 as Float>::ln(3.0),
        <f64 as Float>::ln(6.0),
    ];
    let mut rel = [0_i64; 3]; // One output coefficient per dimensionless value.
    let iterations = pslq(&x, 100, 1000, &mut rel)?;
    assert_eq!(rel, [1, 1, -1]); // ln(2) + ln(3) - ln(6) = 0.
    assert!(pslq(&x, 100, 0, &mut rel).is_err());
    println!("relation={rel:?}, iterations={iterations}");
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn lll_lattice_basis_reduction_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::lll_reduce;

    let mut basis = [1_i64, 0, 5, 1]; // Rows (1, 0) and (5, 1), dimensionless.
    let swaps = lll_reduce(&mut basis, 2)?; // Each vector has two coordinates.
    assert_eq!(basis, [1, 0, 0, 1]);
    assert_eq!(swaps, 0); // Size reduction can change a basis without swapping.
    assert_eq!(lll_reduce(&mut basis, 2)?, 0);
    let mut dependent = [1_i64, 0, 2, 0];
    assert!(lll_reduce(&mut dependent, 2).is_err());
    println!("basis={basis:?}, swaps={swaps}");
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn mathematical_constants_double_double_block_1() {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::{Constant, constant, constant_dd};

    let pi = constant::<f64>(Constant::Pi);
    let pi32 = constant::<f32>(Constant::Pi);
    let (hi, lo) = constant_dd(Constant::Pi);
    assert_eq!(pi.to_bits(), core::f64::consts::PI.to_bits());
    assert_eq!(pi32.to_bits(), core::f32::consts::PI.to_bits());
    assert_eq!(hi.to_bits(), pi.to_bits());
    assert!(lo.abs() <= hi.abs() * f64::EPSILON / 2.0);
    assert_eq!((hi + lo).to_bits(), hi.to_bits()); // A plain sum loses the extra precision.
    println!("pi32={pi32}, hi={hi}, lo={lo}");
}

#[test]
fn recognize_constants_with_pslq_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::{Constant, constant, find_poly, identify_linear};

    let mut polynomial = [0_i64; 3]; // Constant, linear, quadratic coefficients.
    find_poly(constant::<f64>(Constant::Sqrt2), 100, 1000, &mut polynomial)?;
    assert_eq!(polynomial, [-2, 0, 1]); // x^2 - 2 = 0.
    let pi = constant::<f64>(Constant::Pi);
    let x = 0.5 + 2.0 * pi; // Dimensionless value to recognize.
    let mut linear = [0_i64; 3];
    identify_linear(x, &[1.0, pi], 100, 1000, &mut linear)?;
    assert_eq!(linear, [2, -1, -4]); // 2*x - 1 - 4*pi = 0.
    assert!(find_poly(x, 100, 0, &mut polynomial).is_err());
    println!("polynomial={polynomial:?}, linear={linear:?}");
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn plan_acknowledges_present_matrix_and_binding_surfaces() {
    // Given the implemented matrix API and bindings, when PLAN.md is read, then they are named
    // as present and the deferred work is listed separately.
    let plan = include_str!("../PLAN.md");
    for name in [
        "hermite_normal_form",
        "smith_normal_form",
        "integer_kernel",
        "solve_integer",
    ] {
        assert!(plan.contains(name), "{name}");
    }
    for dir in ["capi/", "python/", "go/", "wasm/"] {
        assert!(plan.contains(dir), "{dir}");
    }
    assert!(plan.contains("Later, not in 0.1"));
}

// BEGIN README EXAMPLES

#[test]
fn readme_example_quick_start_error() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::{Error, pell};
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    match pell(49) {
        Ok((x, y)) => println!("{x} {y}"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("bad input {name}: {reason}");
        }
        Err(error) => println!("{error}"),
    }
    assert_eq!(out.trim_end(), readme_output("## Quick start"));
    Ok(())
}

#[test]
fn readme_example_cf_terms() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::cf_terms;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let mut terms = [0_i64; 4];
    let (count, complete) = cf_terms(core::f64::consts::PI, &mut terms)?;
    println!("{count} {complete} {terms:?}");
    assert_eq!(out.trim_end(), readme_output("### `cf_terms`\n"));
    Ok(())
}

#[test]
fn readme_example_convergents() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::convergents;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let terms = [3_i64, 7, 15, 1];
    let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
    convergents(&terms, &mut p, &mut q)?;
    println!("{p:?} {q:?}");
    assert_eq!(out.trim_end(), readme_output("### `convergents`\n"));
    Ok(())
}

#[test]
fn readme_example_cf_value() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::cf_value;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let value: f64 = cf_value(&[3, 7, 15, 1])?;
    println!("{value}");
    assert_eq!(out.trim_end(), readme_output("### `cf_value`\n"));
    Ok(())
}

#[test]
fn readme_example_best_rational() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::best_rational;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let (num, den) = best_rational(core::f64::consts::PI, 100)?;
    println!("{num}/{den}");
    assert_eq!(out.trim_end(), readme_output("### `best_rational`\n"));
    Ok(())
}

#[test]
fn readme_example_rational_within() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::rational_within;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let (num, den) = rational_within(0.3333_f64, 0.001)?;
    println!("{num}/{den}");
    assert_eq!(out.trim_end(), readme_output("### `rational_within`\n"));
    Ok(())
}

#[test]
fn readme_example_sqrt_cf() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::sqrt_cf;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let mut terms = [0_u64; 8];
    let (first, period) = sqrt_cf(23, &mut terms);
    println!("{first} {period} {:?}", &terms[..period]);
    assert_eq!(out.trim_end(), readme_output("### `sqrt_cf`\n"));
    Ok(())
}

#[test]
fn readme_example_pell() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::pell;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let (x, y) = pell(61)?;
    println!("{x} {y}");
    assert_eq!(out.trim_end(), readme_output("### `pell`\n"));
    Ok(())
}

#[test]
fn readme_example_pade() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::pade;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    // The series of exp(x): 1 + x + x^2/2 + x^3/6 + x^4/24.
    let c = [1.0_f64, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0];
    #[rustfmt::skip]
    let (mut num, mut den, mut work) =
        ([0.0_f64; 3], [0.0_f64; 3], [0.0_f64; 6]);
    pade(&c, &mut num, &mut den, &mut work)?;
    println!("{num:?} {den:?}");
    assert_eq!(out.trim_end(), readme_output("### `pade`\n"));
    Ok(())
}

#[test]
fn readme_example_pade_eval() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::pade_eval;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    // (1 + 2x) / (1 + x) at x = 3.
    let value = pade_eval(&[1.0_f64, 2.0], &[1.0, 1.0], 3.0)?;
    println!("{value}");
    assert_eq!(out.trim_end(), readme_output("### `pade_eval`\n"));
    Ok(())
}

#[test]
fn readme_example_pslq() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::pslq;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    // ln 2 + ln 3 - ln 6 = 0.
    let x = [2.0_f64.ln(), 3.0_f64.ln(), 6.0_f64.ln()];
    let mut rel = [0_i64; 3];
    let steps = pslq(&x, 100, 1000, &mut rel)?;
    println!("{rel:?} after {steps} steps");
    assert_eq!(out.trim_end(), readme_output("### `pslq`\n"));
    Ok(())
}

#[test]
fn readme_example_lll_reduce() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::lll_reduce;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let mut basis = [1_i64, 1, 1, -1, 0, 2, 3, 5, 6];
    let swaps = lll_reduce(&mut basis, 3)?;
    println!("{swaps} swaps, {basis:?}");
    assert_eq!(out.trim_end(), readme_output("### `lll_reduce`\n"));
    Ok(())
}

#[test]
fn readme_example_constant() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::{Constant, constant};
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let a: f64 = constant(Constant::Pi);
    let b = constant::<f32>(Constant::Pi);
    println!("{a} {b}");
    assert_eq!(out.trim_end(), readme_output("### `constant`\n"));
    Ok(())
}

#[test]
fn readme_example_constant_dd() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::{Constant, constant_dd};
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let (hi, lo) = constant_dd(Constant::Pi);
    println!("{hi} {lo:e}");
    assert_eq!(out.trim_end(), readme_output("### `constant_dd`\n"));
    Ok(())
}

#[test]
fn readme_example_find_poly() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::find_poly;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let mut coeffs = [0_i64; 3];
    find_poly(2.0_f64.sqrt(), 100, 1000, &mut coeffs)?;
    println!("{coeffs:?}");
    assert_eq!(out.trim_end(), readme_output("### `find_poly`\n"));
    Ok(())
}

#[test]
fn readme_example_identify_linear() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::identify_linear;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*)?
        };
    }

    let pi = core::f64::consts::PI;
    let mut coeffs = [0_i64; 3];
    // Is x = 0.5 + 2 pi a mix of 1 and pi?
    identify_linear(0.5 + 2.0 * pi, &[1.0, pi], 100, 1000, &mut coeffs)?;
    println!("{coeffs:?}");
    assert_eq!(out.trim_end(), readme_output("### `identify_linear`\n"));
    Ok(())
}
// END README EXAMPLES
