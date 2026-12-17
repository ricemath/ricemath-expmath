//! Compares the public Rust functions with the port table of the Go module.
//! The check is here because a Go test must not read files above `go/`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const MODULES: [&str; 7] = [
    include_str!("../src/contfrac.rs"),
    include_str!("../src/identify.rs"),
    include_str!("../src/lll.rs"),
    include_str!("../src/pade.rs"),
    include_str!("../src/pslq.rs"),
    include_str!("../src/quadratic.rs"),
    include_str!("../src/rational.rs"),
];

#[test]
fn every_rust_function_has_a_go_function() {
    // Given the Rust sources and the Go port table, when their names are compared, then they match.
    let go = Path::new(env!("CARGO_MANIFEST_DIR")).join("go");
    if !go.is_dir() {
        return; // The crates.io package has no go/ folder.
    }
    let test = fs::read_to_string(go.join("rational_test.go")).expect("read the Go test");
    let (_, rest) = test
        .split_once("ports := map[string]any{\n")
        .expect("port table");
    let (table, _) = rest.split_once("\n\t}\n").expect("end of port table");
    // The quoted strings of the table are its keys.
    let ports: BTreeSet<&str> = table.split('"').skip(1).step_by(2).collect();

    let functions: BTreeSet<&str> = MODULES
        .iter()
        .filter_map(|source| source.split("#[cfg(test)]").next())
        .flat_map(str::lines)
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter_map(|line| line.split(['<', '(']).next())
        .collect();

    assert_eq!(functions, ports);
    assert_eq!(ports.len(), 27);
}
