//! Checks the Rust examples and their printed results on the worked examples page.

fn page() -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !path.exists() {
        eprintln!("worked examples page is absent from this package; skipping page check");
        return None;
    }
    Some(std::fs::read_to_string(path).expect("read worked examples page"))
}

fn output_after<'a>(text: &'a str, marker: &str) -> &'a str {
    let section = text.split(marker).nth(1).expect("example heading");
    let (_, rest) = section
        .split_once("```text\n")
        .expect("printed result block");
    rest.split_once("\n```").expect("end of result block").0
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
fn rust_blocks_match_tested_examples() {
    let Some(text) = page() else {
        return;
    };
    let source = include_str!("worked_examples.rs");
    let bodies: Vec<_> = text
        .split("```rust\n")
        .skip(1)
        .filter_map(|block| block.split_once("\n```").map(|(body, _)| body))
        .collect();
    assert_eq!(bodies.len(), 3);
    for body in bodies {
        let (uses, code): (Vec<_>, Vec<_>) =
            body.lines().partition(|line| line.starts_with("use "));
        for line in uses {
            assert!(
                source.contains(&format!("    {line}")),
                "untested import: {line}"
            );
        }
        assert!(
            source.contains(&indented_rust_body(&code.join("\n"))),
            "Rust block differs from its tested body: {body}"
        );
    }
}

#[test]
fn circular_part_example_prints_fraction() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::best_rational;

    let Some(text) = page() else {
        return Ok(());
    };
    let mut output = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(output, $($arg)*)?
        };
    }

    let (p, q) = best_rational(core::f64::consts::PI, 113)?;
    println!("{p}/{q}");
    assert_eq!(
        output.trim_end(),
        output_after(&text, "## Estimate a circular part from its diameter")
    );
    Ok(())
}

#[test]
fn panel_diagonal_example_prints_pell_solution() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::pell;

    let Some(text) = page() else {
        return Ok(());
    };
    let mut output = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(output, $($arg)*)?
        };
    }

    let (x, y) = pell(3)?;
    println!("x={x}, y={y}");
    assert_eq!(
        output.trim_end(),
        output_after(&text, "## Check a square panel diagonal")
    );
    Ok(())
}

#[test]
fn growth_example_prints_pade_estimate() -> Result<(), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    use ricemath_expmath::{pade, pade_eval};

    let Some(text) = page() else {
        return Ok(());
    };
    let mut output = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(output, $($arg)*)?
        };
    }

    let coefficients = [1.0_f64, 1.0, 0.5];
    let (mut numerator, mut denominator, mut work) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    pade(&coefficients, &mut numerator, &mut denominator, &mut work)?;
    let value = pade_eval(&numerator, &denominator, 0.5)?;
    println!("{value:.10}");
    assert_eq!(
        output.trim_end(),
        output_after(&text, "## Approximate one step of growth")
    );
    Ok(())
}
