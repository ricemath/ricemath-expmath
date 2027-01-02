//! Lll rows: the five public functions of `src/lll.rs`,
//! computed by the Rust library. Row: `Lll`, name, the size (`dim` or `cols`), the list, result.
//! Integers are decimal and a list joins its items with `,`. The result of a call that works is
//! `COUNT;LIST` (the swaps or the rank, then the whole list after the call); an error is
//! `InvalidInput:NAME:REASON` or `NoValue:REASON`. The inputs are in this source only: the
//! `lll_reduce` inputs are those of the rows of `tests/fixtures/cases.tsv`, then the edges.
use ricemath_expmath::Error;
use ricemath_expmath::lll::{
    hermite_normal_form, integer_kernel, lll_reduce, smith_normal_form, solve_integer,
};
use std::io::{self, Write};

fn error_text(error: Error) -> String {
    match error {
        Error::InvalidInput { name, reason } => format!("InvalidInput:{name}:{reason}"),
        Error::NoValue { reason } => format!("NoValue:{reason}"),
        _ => String::from("other"),
    }
}

fn ints(v: &[i64]) -> String {
    v.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
}

/// `(dim, basis)` inputs of `lll_reduce`: the fixture inputs, then entry limits and edges.
const LLL: &[(usize, &[i64])] = &[
    (2, &[1, 2, 2, 4]),                                     // dependent
    (0, &[1, 2]),                                           // dim0
    (9, &[0, 1, 2, 3, 4, 5, 6, 7, 8]),                      // dim9
    (2, &[]),                                               // empty
    (2, &[1_048_577, 0, 0, 1]),                             // entry_big
    (2, &[201, 37, 1648, 297]),                             // gauss2
    (4, &[1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]), // identity4
    (1, &[1, 2, 3, 4, 5, 6, 7, 8, 9]),                      // nine_vectors
    (2, &[3, 4]),                                           // one_vector
    (2, &[1, 2, 3]),                                        // ragged
    (
        4,
        &[
            -64, -37, -62, -41, -51, -58, -83, -79, -42, -65, -18, -91, 16, -56, 59, 69,
        ],
    ), // random4
    (
        5,
        &[
            994_707, -952_757, -228_937, 749_694, -733_689, -673_416, 297_925, 363_888, 952_626,
            990_476, 361_390, -463_473, -263_751, -53_805, -647_322, -663_552, 149_728, -774_537,
            1_007_633, 217_894, -882_823, 827_294, 794_014, 980_566, -890_744,
        ],
    ), // random5_big
    (
        6,
        &[
            -76, -23, 100, -58, 37, 55, 42, 65, -16, 53, 41, 84, -36, 1, 19, 56, 48, 50, -73, 30,
            -7, 40, 12, -93, 84, 87, -32, -21, -54, 8, -92, 2, 59, -13, -55, -22,
        ],
    ), // random6
    (
        8,
        &[
            25, -70, -61, 29, -4, 61, -18, 73, 68, 1, -54, -47, 30, -56, 68, -31, 67, 3, 5, -41,
            39, 48, -68, 37, -28, 18, -89, -43, -20, -71, 58, -80, 35, 93, 74, 81, 44, -18, 35,
            -51, -15, -74, -17, 80, 20, 46, -71, 13, -38, -35, 34, 46, 15, -46, 80, 76, 15, -40,
            -36, -74, -55, 59, -48, -70,
        ],
    ), // random8
    (4, &[1, 0, 0, 100_000, 0, 1, 0, 314_159, 0, 0, 1, 986_960]), // relation_pi
    (3, &[1, 1, 1, -1, 0, 2, 3, 5, 7]),                     // small3
    (5, &[1, 2, 3, 4, 5, 2, 3, 5, 7, 11]),                  // wide2x5
    (2, &[0, 0, 1, 2]),                                     // zero_vector
    (2, &[1, 0, 5, 1]),
    (2, &[1_048_576, 0, 0, -1_048_576]),
    (2, &[1_048_576, 1_048_575, 1_048_575, 1_048_574]),
    (1, &[5]),
    (1, &[3, 5, 7]),
    (1, &[0]),
    (8, &[1, 0, 0, 0, 0, 0, 0, 0]),
    (3, &[0, 0, 0]),
    (2, &[-1_048_577, 0, 0, 1]),
    (2, &[3, 1, 6, 2]),
    (3, &[1, 2, 3, 4, 5, 6, 7, 8, 10]),
];

/// `(cols, matrix)` inputs of `hermite_normal_form`.
const HNF: &[(usize, &[i64])] = &[
    (2, &[2, 4, 4, -6]),
    (2, &[0, 0, 0, 0]),
    (2, &[-3, 6]),
    (2, &[1, 2, 2, 4]),
    (3, &[2, 3, 6, 4, 9, 2, 5, 7, 1]),
    (3, &[6, 4, 2, 3, 2, 1]),
    (1, &[4, 6, -8]),
    (1, &[0]),
    (4, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
    (2, &[-2, -4, 3, 5, 0, 7]),
    (3, &[1_048_576, -1_048_576, 1_048_575, 1, 1, 1]),
    (0, &[1, 2]),
    (9, &[1, 2, 3, 4, 5, 6, 7, 8, 9]),
    (2, &[1, 2, 3]),
    (2, &[]),
    (1, &[1, 2, 3, 4, 5, 6, 7, 8, 9]),
    (2, &[1, 2, 3, -1_048_577]),
];

/// `(cols, matrix, diag length)` inputs of `smith_normal_form`.
const SNF: &[(usize, &[i64], usize)] = &[
    (2, &[2, 4, 6, 8], 2),
    (2, &[0, 0, 0, 0], 2),
    (3, &[2, 0, 0, 0, 3, 0, 0, 0, 6], 3),
    (3, &[6, 4, 2, 3, 2, 1], 2),
    (2, &[1, 2, 3, 4, 5, 6], 2),
    (1, &[4, 6, -8], 1),
    (2, &[2, 4, 6, 8], 1),
    (0, &[1, 2], 1),
    (2, &[1, 2, 3], 2),
    (2, &[1, 2, 3, -1_048_577], 2),
    (2, &[-3, 6], 1),
    (2, &[2, 0, 0, 3], 2),
];

/// `(cols, matrix, kernel length)` inputs of `integer_kernel`.
const KER: &[(usize, &[i64], usize)] = &[
    (3, &[1, 1, 1], 9),
    (3, &[1, 2, 3, 4, 5, 6], 9),
    (2, &[1, 0, 0, 1], 4),
    (2, &[2, 4], 6),
    (3, &[1, 2, 3], 8),
    (0, &[1], 1),
    (3, &[1, 2], 9),
    (8, &[1; 8], 64),
    (4, &[1, -1, 0, 0], 16),
    (3, &[1_048_577, 0, 0], 9),
    (1, &[0], 1),
];

/// `(cols, matrix, b, x length)` inputs of `solve_integer`.
const SOLVE: &[(usize, &[i64], &[i64], usize)] = &[
    (2, &[1, 1, 1, -1], &[5, 1], 2),
    (2, &[2, 4], &[6], 2),
    (2, &[2, 4], &[5], 2),
    (3, &[1, 2, 3], &[6], 4),
    (2, &[1, 0, 0, 1], &[3, 4], 2),
    (2, &[1, 0, 0, 1], &[3], 2),
    (2, &[1, 0, 0, 1], &[3, 4], 1),
    (2, &[1, 0, 0, 1], &[1_048_577, 4], 2),
    (0, &[1], &[1], 1),
    (3, &[1, 2], &[1], 3),
    (2, &[1, 1, 2, 2], &[1, 3], 2),
    (1, &[3], &[7], 1),
    (1, &[3], &[9], 1),
];

pub(crate) fn emit(out: &mut impl Write) -> io::Result<()> {
    for &(dim, basis) in LLL {
        let mut b = basis.to_vec();
        let text = match lll_reduce(&mut b, dim) {
            Ok(swaps) => format!("{swaps};{}", ints(&b)),
            Err(e) => error_text(e),
        };
        writeln!(out, "Lll\tlll_reduce\t{dim}\t{}\t{text}", ints(basis))?;
    }
    for &(cols, matrix) in HNF {
        let mut a = matrix.to_vec();
        let text = match hermite_normal_form(&mut a, cols) {
            Ok(rank) => format!("{rank};{}", ints(&a)),
            Err(e) => error_text(e),
        };
        writeln!(
            out,
            "Lll\thermite_normal_form\t{cols}\t{}\t{text}",
            ints(matrix)
        )?;
    }
    for &(cols, matrix, dlen) in SNF {
        let mut a = matrix.to_vec();
        let mut diag = vec![0_i64; dlen];
        let text = match smith_normal_form(&mut a, cols, &mut diag) {
            Ok(rank) => format!("{rank};{};{}", ints(&a), ints(&diag)),
            Err(e) => error_text(e),
        };
        writeln!(
            out,
            "Lll\tsmith_normal_form\t{cols}\t{}\t{dlen}\t{text}",
            ints(matrix)
        )?;
    }
    for &(cols, matrix, klen) in KER {
        let mut k = vec![7_i64; klen];
        let text = match integer_kernel(matrix, cols, &mut k) {
            Ok(dim) => format!("{dim};{}", ints(&k)),
            Err(e) => error_text(e),
        };
        writeln!(
            out,
            "Lll\tinteger_kernel\t{cols}\t{}\t{klen}\t{text}",
            ints(matrix)
        )?;
    }
    for &(cols, matrix, b, xlen) in SOLVE {
        let mut x = vec![7_i64; xlen];
        let text = match solve_integer(matrix, cols, b, &mut x) {
            Ok(()) => ints(&x),
            Err(e) => error_text(e),
        };
        writeln!(
            out,
            "Lll\tsolve_integer\t{cols}\t{}\t{}\t{xlen}\t{text}",
            ints(matrix),
            ints(b)
        )?;
    }
    Ok(())
}
