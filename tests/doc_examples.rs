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
    assert_eq!(bodies.len(), 1);
    for body in bodies {
        let indented = body
            .lines()
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("    {line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(source.contains(&indented));
    }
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
            let indented = body
                .lines()
                .map(|line| {
                    if line.is_empty() {
                        String::new()
                    } else {
                        format!("    {line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                test.contains(&indented),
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
            assert!(
                !link.contains("://"),
                "external link in {}: {link}",
                page.display()
            );
            let target = link.split('#').next().ok_or("missing link path")?;
            let resolved = if target.is_empty() {
                page.clone()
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
    for suffix in readme.split("](docs/guide/").skip(1) {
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
    use std::io::Write as _;

    let x = [
        <f64 as Float>::ln(2.0),
        <f64 as Float>::ln(3.0),
        <f64 as Float>::ln(6.0),
    ];
    let mut rel = [0_i64; 3]; // One output coefficient per dimensionless value.
    let iterations = pslq(&x, 100, 1000, &mut rel)?;
    assert_eq!(rel, [1, 1, -1]); // ln(2) + ln(3) - ln(6) = 0.
    assert!(pslq(&x, 100, 0, &mut rel).is_err());
    writeln!(
        std::io::stdout(),
        "relation={rel:?}, iterations={iterations}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn lll_lattice_basis_reduction_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::lll_reduce;
    use std::io::Write as _;

    let mut basis = [1_i64, 0, 5, 1]; // Rows (1, 0) and (5, 1), dimensionless.
    let swaps = lll_reduce(&mut basis, 2)?; // Each vector has two coordinates.
    assert_eq!(basis, [1, 0, 0, 1]);
    assert_eq!(swaps, 0); // Size reduction can change a basis without swapping.
    assert_eq!(lll_reduce(&mut basis, 2)?, 0);
    let mut dependent = [1_i64, 0, 2, 0];
    assert!(lll_reduce(&mut dependent, 2).is_err());
    writeln!(std::io::stdout(), "basis={basis:?}, swaps={swaps}")?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn mathematical_constants_double_double_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::{Constant, constant, constant_dd};
    use std::io::Write as _;

    let pi = constant::<f64>(Constant::Pi);
    let pi32 = constant::<f32>(Constant::Pi);
    let (hi, lo) = constant_dd(Constant::Pi);
    assert_eq!(pi.to_bits(), core::f64::consts::PI.to_bits());
    assert_eq!(pi32.to_bits(), core::f32::consts::PI.to_bits());
    assert_eq!(hi.to_bits(), pi.to_bits());
    assert!(lo.abs() <= hi.abs() * f64::EPSILON / 2.0);
    assert_eq!((hi + lo).to_bits(), hi.to_bits()); // A plain sum loses the extra precision.
    writeln!(std::io::stdout(), "pi32={pi32}, hi={hi}, lo={lo}")?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn recognize_constants_with_pslq_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the documented inputs, when the public calls run, then the asserted results hold.
    use ricemath_expmath::{Constant, constant, find_poly, identify_linear};
    use std::io::Write as _;

    let mut polynomial = [0_i64; 3]; // Constant, linear, quadratic coefficients.
    find_poly(constant::<f64>(Constant::Sqrt2), 100, 1000, &mut polynomial)?;
    assert_eq!(polynomial, [-2, 0, 1]); // x^2 - 2 = 0.
    let pi = constant::<f64>(Constant::Pi);
    let x = 0.5 + 2.0 * pi; // Dimensionless value to recognize.
    let mut linear = [0_i64; 3];
    identify_linear(x, &[1.0, pi], 100, 1000, &mut linear)?;
    assert_eq!(linear, [2, -1, -4]); // 2*x - 1 - 4*pi = 0.
    assert!(find_poly(x, 100, 0, &mut polynomial).is_err());
    writeln!(
        std::io::stdout(),
        "polynomial={polynomial:?}, linear={linear:?}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}
