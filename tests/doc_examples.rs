//! Executable README examples and checks that the published example matches its test.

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
