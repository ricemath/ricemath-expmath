# Native Blood replay. Rust supplies the fresh expected values on every run.
set -eu
require_tool blood
python3 -I tools/blood_gate.py policy
python3 -I tools/blood_gate.py names
node --test tests/blood_gate.mjs
python3 -I - <<'PY'
import shutil
from pathlib import Path

target = Path('target/blood')
if target.exists():
    shutil.rmtree(target)
work = target / 'work'
work.parent.mkdir(parents=True, exist_ok=True)
shutil.copytree('blood', work, ignore=shutil.ignore_patterns('.blood'))
for source in Path('blood/expmath').glob('math_*.blood'):
    (work / 'check' / source.name).write_text(
        source.read_text().replace('namespace ricemath_expmath', 'namespace check'))
PY
nice -n 10 cargo build --offline --locked --quiet -j 2 --example blood_table
reference_lib=$(python3 -I tools/blood_reference.py)
nice -n 10 rustc --edition=2024 -C opt-level=0 \
    --extern "libm=$reference_lib" -L "dependency=$(dirname "$reference_lib")" \
    target/blood/reference.rs -o target/blood/reference
nice -n 10 cargo run --offline --locked --quiet -j 2 --example blood_table -- target/blood/reference > target/blood/table.tsv
nice -n 10 cargo run --offline --locked --quiet -j 2 --example blood_table -- target/blood/reference > target/blood/table-again.tsv
cmp target/blood/table.tsv target/blood/table-again.tsv
(
    cd target/blood/work
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    nice -n 10 blood check
    blood_test_output=$(nice -n 10 blood test 2>&1) || { printf '%s\n' "$blood_test_output"; exit 1; }
    printf '%s\n' "$blood_test_output"
    (cd ../../.. && python3 -I tools/blood_gate.py tests "$blood_test_output" target/blood/work)
    nice -n 10 blood lint
    nice -n 10 blood build check.main -o ../check
    nice -n 10 blood build example.main -o ../example
    nice -n 10 ../example > ../example.actual
)
python3 -I tools/blood_gate.py page target/blood/example.actual
# All damaged tables are ephemeral inputs, never expected results or inventories.
python3 -I - <<'PY'
import subprocess
import tempfile
from pathlib import Path

root = Path.cwd()
program = root / 'target/blood/check'
work = root / 'target/blood/work'
table = root / 'target/blood/table.tsv'
rows = table.read_text().splitlines(keepends=True)
prefix = 'ERROR: the Blood functions and the table'

def replay(path):
    return subprocess.run(['bash', '-c', 'ulimit -v 8388608 && exec nice -n 10 "$@"',
                           'blood-replay', str(program), str(path)],
                          cwd=work, capture_output=True,
                          text=True, timeout=30, check=False)

clean = replay(table)
if clean.returncode != 0 or clean.stdout != f'Compared {len(rows)} lines\n':
    raise SystemExit(f'fresh native replay failed: {clean.stdout}{clean.stderr}')
print(clean.stdout, end='')
first_pslq = next(i for i, r in enumerate(rows) if r.startswith('Pslq\tpslq\t'))
first_pell = next(i for i, r in enumerate(rows) if r.startswith('Quadratic\tpell\t'))
first_rational = next(i for i, r in enumerate(rows) if r.startswith('Rational\tbest_rational\t'))
first_constant = next(i for i, r in enumerate(rows) if r.startswith('Constants\tconstant_f32\t'))
# These mutations exercise coverage, multiplicity, exact text, dispatch and reasons.
mutations = {
    'removed': rows[1:],
    'duplicated': rows + rows[:1],
    'bit': [rows[0].replace('invalid', 'hnvalid', 1)] + rows[1:],
    'unknown': [rows[0].replace('InvalidInput', 'Unknown', 1)] + rows[1:],
    'missing': [row for row in rows if not row.startswith('NoValue\t')],
    'reason': [rows[0].replace('\tr\t', '\twrong reason\t')] + rows[1:],
    'no_contfrac': [row for row in rows if not row.startswith('Contfrac\t')],
    'no_pslq': [row for row in rows if not row.startswith('Pslq\t')],
    'no_pslq_f32': [row for row in rows if not row.startswith('Pslq\tpslq_f32\t')],
    'no_identify': [row for row in rows if not row.startswith('Identify\t')],
    'no_find_poly_f32': [row for row in rows if not row.startswith('Identify\tfind_poly_f32\t')],
    'no_constants': [row for row in rows if not row.startswith('Constants\t')],
    'no_constant_dd': [row for row in rows if not row.startswith('Constants\tconstant_dd\t')],
    'no_quadratic': [row for row in rows if not row.startswith('Quadratic\t')],
    'no_rational': [row for row in rows if not row.startswith('Rational\t')],
    'no_rational_within_f32': [row for row in rows if not row.startswith('Rational\trational_within_f32\t')],
    'one_rational_line': rows[:first_rational] + rows[first_rational + 1:],
    'no_pell_general': [row for row in rows if not row.startswith('Quadratic\tpell_general\t')],
    'one_pell_line': rows[:first_pell] + rows[first_pell + 1:],
    'one_pslq_line': rows[:first_pslq] + rows[first_pslq + 1:],
    'one_constants_line': rows[:first_constant] + rows[first_constant + 1:],
    'no_lll_solve_integer': [row for row in rows if not row.startswith('Lll\tsolve_integer\t')],
    'no_lll_smith': [row for row in rows if not row.startswith('Lll\tsmith_normal_form\t')],
    'empty': [],
}
with tempfile.TemporaryDirectory(dir=table.parent) as directory:
    for name, damaged in mutations.items():
        path = Path(directory).resolve() / f'{name}.tsv'
        path.write_text(''.join(damaged))
        result = replay(path)
        lines = (result.stdout + result.stderr).splitlines()
        if result.returncode == 0 or not lines or not lines[-1].startswith(prefix):
            raise SystemExit(f'{name}: expected rejection: {result.stdout}{result.stderr}')
        print(f'{name}: rejected')
# Exercise every error row and deterministic samples from every kernel.
with tempfile.TemporaryDirectory(dir=table.parent) as directory:
    path = Path(directory).resolve() / 'damaged.tsv'
    # Retain exhaustive error-row damage checks; sample each kernel boundary and
    # deterministic range to keep this validation bounded independently of table size.
    indices = set(range(6))
    for index, row in enumerate(rows):
        if row.startswith(('Kernel\t', 'Reduce\t', 'Large\t', 'Inverse\t')) and (index % 2053 == 0 or index == len(rows) - 1):
            indices.add(index)
        elif row.startswith(('Contfrac\t', 'Pslq\t', 'Constants\t', 'Identify\t', 'Quadratic\t')) and index % 13 == 0:
            indices.add(index)
        elif row.startswith('Rational\t') and index % 97 == 0:
            indices.add(index)
    for index in sorted(indices):
        row = rows[index]
        for damaged in (rows[:index] + rows[index + 1:], rows + [row],
                        rows[:index] + [(row.replace(':', ';', 1) if index < 6 else row.rstrip('\n') + '0\n')] + rows[index + 1:]):
            path.write_text(''.join(damaged))
            result = replay(path)
            if result.returncode == 0 or not (result.stdout + result.stderr).splitlines()[-1].startswith(prefix):
                raise SystemExit(f'row {index}: damaged table accepted')
print('Blood replay: coverage, multiplicity, dispatch and reasons checked')
PY
