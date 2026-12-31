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

#[test]
fn circular_part_example_prints_fraction() -> Result<(), ricemath_expmath::Error> {
    use std::fmt::Write as _;

    let Some(text) = page() else {
        return Ok(());
    };
    let (p, q) = ricemath_expmath::best_rational(core::f64::consts::PI, 113)?;
    let mut printed = String::new();
    writeln!(printed, "{p}/{q}").expect("write result");
    assert_eq!(
        printed.trim_end(),
        output_after(&text, "## Estimate a circular part from its diameter")
    );
    Ok(())
}

#[test]
fn panel_diagonal_example_prints_pell_solution() -> Result<(), ricemath_expmath::Error> {
    use std::fmt::Write as _;

    let Some(text) = page() else {
        return Ok(());
    };
    let (x, y) = ricemath_expmath::pell(3)?;
    let mut printed = String::new();
    writeln!(printed, "x={x}, y={y}").expect("write result");
    assert_eq!(
        printed.trim_end(),
        output_after(&text, "## Check a square panel diagonal")
    );
    Ok(())
}

#[test]
fn growth_example_prints_pade_estimate() -> Result<(), ricemath_expmath::Error> {
    use ricemath_expmath::{pade, pade_eval};
    use std::fmt::Write as _;

    let Some(text) = page() else {
        return Ok(());
    };
    let coefficients = [1.0_f64, 1.0, 0.5];
    let (mut numerator, mut denominator, mut work) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    pade(&coefficients, &mut numerator, &mut denominator, &mut work)?;
    let value = pade_eval(&numerator, &denominator, 0.5)?;
    let mut printed = String::new();
    writeln!(printed, "{value:.10}").expect("write result");
    assert_eq!(
        printed.trim_end(),
        output_after(&text, "## Approximate one step of growth")
    );
    Ok(())
}
