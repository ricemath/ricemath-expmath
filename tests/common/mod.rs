//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/cases.tsv` (f64) or
//! `cases_f32.tsv` (f32). A row checks one component (`index`) of the result vector of one case.
//! The checks are written in the header of each fixture file and in the doc of [`replay`]. The
//! helper collects every failed check and returns them as an `Err` with the text
//! `failed rows`; a test unwraps the result. Route P is in the test files.
//! `tests/replay_guard.rs` proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|case| -> Result<Vec<Out>, Error>` that
//! returns the whole result vector of the case. [`Out::I`] is an exact integer (an integer
//! row: o is an integer), [`Out::F`] a float (a float row); [`fl`] converts a value of the type,
//! and `Out::from` an integer (`i64`, `u64`, `u32`, `usize`, `bool`). The accessors of [`Case`]
//! read column `args` (a comma list): [`Case::arg`] (one float in the type), [`Case::int`] and
//! [`Case::uint`] (one integer), [`Case::size`] (one `usize`), [`Case::floats`] and
//! [`Case::ints`] (a run of values), [`Case::len`] (the number of values). Examples:
//! `|c| { let mut t = vec![0; c.size(1)]; let (n, done) = cf_terms(c.arg::<T>(0), &mut t)?; ... }`
//! and `|c| Ok(vec![fl(cf_value::<T>(&c.ints(0, c.len()))?)])`.
//!
//! The helper uses no `panic!`, no `unwrap` and no indexing, so it compiles under the lint
//! tables also outside a test (an example can include it with `#[path]`).

use std::fs;
use std::path::PathBuf;

use ricemath_expmath::{Error, Float};

/// One component of a result vector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Out {
    /// An exact integer (for an integer row).
    I(i128),
    /// A float value, as `f64` (exact for `f32` and `f64`).
    F(f64),
}

impl From<i64> for Out {
    fn from(v: i64) -> Self {
        Self::I(i128::from(v))
    }
}

impl From<u64> for Out {
    fn from(v: u64) -> Self {
        Self::I(i128::from(v))
    }
}

impl From<u32> for Out {
    fn from(v: u32) -> Self {
        Self::I(i128::from(v))
    }
}

impl From<bool> for Out {
    fn from(v: bool) -> Self {
        Self::I(i128::from(v))
    }
}

impl From<usize> for Out {
    fn from(v: usize) -> Self {
        Self::I(i128::try_from(v).unwrap_or(-1))
    }
}

/// A float result of the type `T`, for a float row.
pub(crate) fn fl<T: Float>(v: T) -> Out {
    Out::F(v.to_f64())
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of a float row, in units of `eps * scale` of its row (the bound is
    /// `k`); 0 when the function has only exact rows.
    pub(crate) worst: f64,
}

/// One row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Case {
    /// Column `function`.
    pub(crate) function: String,
    /// Column `case`: the name of the case.
    pub(crate) label: String,
    args: Vec<String>,
    /// Column `index`: the component of the result that the row checks.
    pub(crate) index: usize,
    /// Column `error`: `-` or the error that the row must give.
    pub(crate) error: String,
    /// Column `o`: the oracle value as text (an integer, a float, or `-`).
    pub(crate) o: String,
    scale: f64,
    k: f64,
    x: Option<f64>,
}

fn num(field: &str) -> Result<f64, String> {
    if field == "-" {
        return Ok(f64::NAN);
    }
    field
        .parse()
        .map_err(|e| format!("bad number {field:?}: {e}"))
}

/// True when the text is an integer (digits with an optional sign).
fn is_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

impl Case {
    /// The number of values in column `args`.
    pub(crate) fn len(&self) -> usize {
        self.args.len()
    }

    /// The argument `i` as a float in the type (NaN when missing; the f32 file holds values of
    /// f32, so the conversion is exact).
    pub(crate) fn arg<T: Float>(&self, i: usize) -> T {
        T::from_f64(
            self.args
                .get(i)
                .map_or(Ok(f64::NAN), |a| num(a))
                .unwrap_or(f64::NAN),
        )
    }

    /// The argument `i` as `i64` (0 when missing or not an `i64`).
    pub(crate) fn int(&self, i: usize) -> i64 {
        self.args.get(i).and_then(|a| a.parse().ok()).unwrap_or(0)
    }

    /// The argument `i` as `u64` (0 when missing or not a `u64`).
    pub(crate) fn uint(&self, i: usize) -> u64 {
        self.args.get(i).and_then(|a| a.parse().ok()).unwrap_or(0)
    }

    /// The argument `i` as `usize` (0 when missing or not a `usize`).
    pub(crate) fn size(&self, i: usize) -> usize {
        self.args.get(i).and_then(|a| a.parse().ok()).unwrap_or(0)
    }

    /// The arguments `from..to` as floats in the type.
    pub(crate) fn floats<T: Float>(&self, from: usize, to: usize) -> Vec<T> {
        (from..to).map(|i| self.arg(i)).collect()
    }

    /// The arguments `from..to` as `i64`.
    pub(crate) fn ints(&self, from: usize, to: usize) -> Vec<i64> {
        (from..to).map(|i| self.int(i)).collect()
    }
}

fn fixture_text(name: &str) -> Result<String, String> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// One row from its fields.
fn parse_row(line: &str) -> Result<Case, String> {
    let f: Vec<&str> = line.split('\t').collect();
    let [function, label, args, index, error, o, scale, k, x] = f.as_slice() else {
        return Err(format!("bad row {line:?}"));
    };
    let args = if *args == "-" {
        Vec::new()
    } else {
        args.split(',').map(str::to_string).collect()
    };
    if !is_integer(o) {
        num(o)?;
    }
    Ok(Case {
        function: (*function).to_string(),
        label: (*label).to_string(),
        args,
        index: index
            .parse()
            .map_err(|e| format!("bad index {index:?}: {e}"))?,
        error: (*error).to_string(),
        o: (*o).to_string(),
        scale: num(scale)?,
        k: num(k)?,
        x: if *x == "-" { None } else { Some(num(x)?) },
    })
}

/// Reads `tests/fixtures/cases.tsv` (f64) or `cases_f32.tsv` (f32).
pub(crate) fn cases<T: Float>() -> Result<(String, Vec<Case>), String> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "cases.tsv"
    } else {
        "cases_f32.tsv"
    };
    let text = fixture_text(name)?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = lines
        .next()
        .ok_or_else(|| format!("{name}: no column line"))?;
    if columns != "function\tcase\targs\tindex\terror\to\tscale\tk\tx" {
        return Err(format!("{name}: columns {columns:?}"));
    }
    let mut out = Vec::new();
    for l in lines {
        let c = parse_row(l).map_err(|e| format!("{name}: {e}"))?;
        // Every accessor reads every row once: a row that the accessors cannot read fails here,
        // and no accessor is dead code in a test file that does not use it.
        let n = c.len();
        let _ = (c.arg::<T>(0), c.int(0), c.uint(0), c.size(0));
        let _ = (c.floats::<T>(0, n), c.ints(0, n), fl(T::ZERO));
        out.push(c);
    }
    Ok((name.to_string(), out))
}

/// True when `got` is the error that the column `error` names.
fn error_matches(want: &str, got: &Error) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(w) => matches!(got, Error::InvalidInput { name, .. } if *name == w),
        None => want == "NoValue" && matches!(got, Error::NoValue { .. }),
    }
}

/// Checks one value row against the result vector of its case.
fn check_value<T: Float>(
    c: &Case,
    values: &[Out],
    at: &str,
    report: &mut Report,
    failures: &mut Vec<String>,
) {
    let Some(got) = values.get(c.index) else {
        failures.push(format!("{at}: no value {}", c.index));
        return;
    };
    if is_integer(&c.o) {
        let want: Option<i128> = c.o.parse().ok();
        if Some(*got) != want.map(Out::I) {
            failures.push(format!("{at}: integer row: got {got:?}, oracle {}", c.o));
        }
        return;
    }
    let Out::F(y) = *got else {
        failures.push(format!("{at}: float row: got {got:?}"));
        return;
    };
    let o = num(&c.o).unwrap_or(f64::NAN);
    let unit = T::EPSILON.to_f64() * c.scale;
    let bound = c.k * unit;
    let err = (y - o).abs();
    if unit > 0.0 {
        report.worst = report.worst.max(err / unit);
    }
    let exact_row = c.scale.to_bits() == 0;
    let exact = exact_row && y.to_bits() == o.to_bits();
    if !exact && (err.is_nan() || err > bound || exact_row) {
        failures.push(format!(
            "{at}: route O: got {y:e}, oracle {o:e}, error {err:e}, bound {bound:e}"
        ));
    }
    if let Some(x) = c.x {
        report.x_rows += 1;
        let dx = (y - x).abs();
        if dx.is_nan() || dx > bound + (x - o).abs() {
            failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
        }
    }
}

/// Replays every row of `function` through `f(case)`, which gives the whole result vector of
/// the case (the row checks `values[index]`). The result of a case is computed once for all
/// its rows.
///
/// - Column `error` not `-`: `f` must return that error (`NoValue`, or `InvalidInput` with the
///   name after the colon).
/// - Integer row (o is an integer): the value must be `Out::I(o)`.
/// - Float row: `|y - o| <= k * eps * scale`, `eps` the `EPSILON` of `T`; a row with scale 0
///   must give `o` with the same bits.
/// - Route X, where the row has an `x`: `|y - x| <= k * eps * scale + |x - o|`.
///
/// # Errors
///
/// The text `<file>: <n> failed rows:` and one line for each failed check; or a text that
/// names a fixture file that cannot be read.
pub(crate) fn replay<T, F>(function: &str, f: F) -> Result<Report, String>
where
    T: Float,
    F: Fn(&Case) -> Result<Vec<Out>, Error>,
{
    let (name, all) = cases::<T>()?;
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: Option<(String, Result<Vec<Out>, Error>)> = None;
    for c in all.iter().filter(|c| c.function == function) {
        report.rows += 1;
        let at = format!("{name} {function} {} index={}", c.label, c.index);
        if last.as_ref().is_none_or(|(l, _)| *l != c.label) {
            last = Some((c.label.clone(), f(c)));
        }
        let Some((_, got)) = last.as_ref() else {
            continue;
        };
        if c.error != "-" {
            report.error_rows += 1;
            if !got.as_ref().is_err_and(|e| error_matches(&c.error, e)) {
                failures.push(format!("{at}: expected {}, got {got:?}", c.error));
            }
            continue;
        }
        match got {
            Ok(values) => check_value::<T>(c, values, &at, &mut report, &mut failures),
            Err(e) => failures.push(format!("{at}: expected {}, got the error {e:?}", c.o)),
        }
    }
    if report.rows == 0 {
        return Err(format!("{name}: no rows of {function}"));
    }
    if failures.is_empty() {
        Ok(report)
    } else {
        Err(format!(
            "{name}: {} failed rows:\n{}",
            failures.len(),
            failures.join("\n")
        ))
    }
}
