//! Dependency-free batch timings and checks for the published measurement table.

#[test]
fn documented_measurements_cover_each_batch_and_size() {
    // Given the document, when its table is read, then each case has three positive timings.
    let doc = std::fs::read_to_string("docs/benchmarks.md").unwrap();
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 12);
    for function in ["pade_eval_batch", "series_reciprocal_batch"] {
        for float in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let matches: Vec<_> = rows.iter().filter(|line| {
                    let cells: Vec<_> = line.split('|').map(str::trim).collect();
                    cells.get(1) == Some(&format!("`{function}`").as_str())
                        && cells.get(2) == Some(&float)
                        && cells.get(3) == Some(&size)
                }).collect();
                assert_eq!(matches.len(), 1);
                let cells: Vec<_> = matches[0].split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 8);
                for value in cells.iter().skip(4).take(3) {
                    let timing = value.parse::<f64>().unwrap();
                    assert!(timing.is_finite() && timing > 0.0);
                }
            }
        }
    }
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch -- --ignored --nocapture"));
    assert!(doc.contains("Processor family:"));
    assert!(doc.contains("Compiler:"));
}

#[test]
fn readme_explains_simd_and_equal_bits() {
    // Given the README, when SIMD instructions are read, then activation and equal bits are stated.
    let doc = std::fs::read_to_string("README.md").unwrap();
    assert!(doc.contains("features = [\"simd\"]"));
    assert!(doc.contains("same bits"));
    assert!(doc.contains("AVX2") && doc.contains("NEON"));
}
