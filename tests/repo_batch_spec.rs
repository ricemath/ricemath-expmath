//! Repository test (left out of the crate package): the batch spec checker. It starts python3.
mod tool_present;

use tool_present::tool_present;

#[test]
fn batch_spec_references_reject_missing_evidence() {
    // Given scalar references, when evidence is missing, then the spec checker rejects them.
    if !tool_present("python3", "--version") {
        return;
    }
    let result = std::process::Command::new("python3")
        .args(["-I", "-c", r"
import pathlib
import runpy
from unittest.mock import patch

check = runpy.run_path('tools/check_specs.py')['check_fixture']
where = pathlib.Path('spec/batch.yaml')
parts = ['cases.tsv', 'pade_eval']
assert not check(where, parts, ['batch_kernel', 'pade_eval_batch', 'series_reciprocal_batch'], set())
assert check(where, parts, ['unknown_batch'], set())
assert check(pathlib.Path('spec/pade.yaml'), parts, ['pade_eval_batch'], set())
assert check(where, ['missing.tsv', 'pade_eval'], ['pade_eval_batch'], set())
assert check(where, ['cases.tsv', 'missing'], ['pade_eval_batch'], set())
original = check.__globals__['keys_of']
with patch.dict(check.__globals__, keys_of=lambda f: set() if f == '../data/series.tsv' else original(f)):
    assert check(where, parts, ['series_reciprocal_batch'], set())
read = pathlib.Path.read_text
with patch.object(pathlib.Path, 'read_text', lambda p, **kw: '' if p.name == 'batch.rs' else read(p, **kw)):
    assert 'exact scalar assertion' in check(where, parts, ['batch_kernel'], set())[0]
"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}
