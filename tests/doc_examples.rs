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
fn guide_rust_blocks_match_executable_examples() {
    // Given each guide, when its Rust blocks are extracted, then each body matches a test.
    let guides = [
        include_str!("../docs/guide/continued-fractions-and-convergents.md"),
        include_str!("../docs/guide/best-rational-approximations.md"),
        include_str!("../docs/guide/square-root-periods-and-pell-equation.md"),
        include_str!("../docs/guide/pade-approximants-from-series.md"),
    ];
    let source = include_str!("doc_examples.rs");
    for guide in guides {
        let bodies: Vec<_> = guide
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
            assert!(!link.contains("://"), "external link in {}: {link}", page.display());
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
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    for suffix in readme.split("](docs/guide/").skip(1) {
        let (link, _) = suffix.split_once(')').ok_or("unclosed guide link")?;
        assert!(root.join("docs/guide").join(link).is_file());
        if link != "index.md" {
            assert!(index.contains(&format!("]({link})")), "missing group: {link}");
        }
    }
    Ok(())
}
