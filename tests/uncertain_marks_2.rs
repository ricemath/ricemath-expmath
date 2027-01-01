//! The remaining Padé coefficient-list functions have explicit uncertainty decisions.
#![cfg(test)]

#[test]
fn pade_functions_have_uncertainty_reasons() -> Result<(), Box<dyn core::error::Error>> {
    // Given the assigned functions, when their rows are read, then each has a reason without pending work.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("number-form lists are absent from the unpacked crate; skipping metadata check");
        return Ok(());
    }
    for (module, name) in [
        ("pade", "pade"),
        ("pade", "series_exp"),
        ("pade", "series_log"),
        ("pade", "series_reciprocal"),
    ] {
        let text = std::fs::read_to_string(folder.join(format!("{module}.tsv")))?;
        let mut lines = text.lines();
        let reason_column = lines
            .next()
            .and_then(|header| header.split('\t').position(|column| column == "reason"))
            .ok_or_else(|| format!("{module}::{name}: missing reason column"))?;
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .ok_or_else(|| format!("{module}::{name}: missing function row"))?;
        let reason = row
            .split('\t')
            .nth(reason_column)
            .ok_or_else(|| format!("{module}::{name}: missing reason cell"))?;
        assert!(
            !reason.to_ascii_lowercase().contains("to do"),
            "{module}::{name}: unresolved reason: {reason}"
        );
        assert!(
            reason
                .split("; ")
                .any(|part| part == "uncertain: list input, use Monte Carlo of the caller"),
            "{module}::{name}: coefficient lists require a caller Monte Carlo reason: {reason}"
        );
    }
    Ok(())
}
