# Native Blood replay. Rust supplies the fresh expected values on every run.
set -eu
require_tool blood
python3 -I tools/blood_gate.py policy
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
PY
nice -n 10 cargo run --offline --locked --quiet -j 2 --example blood_table > target/blood/table.tsv
(
    cd target/blood/work
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    nice -n 10 blood check
    blood_test_output=$(nice -n 10 blood test 2>&1) || { printf '%s\n' "$blood_test_output"; exit 1; }
    printf '%s\n' "$blood_test_output"
    (cd ../../.. && python3 -I tools/blood_gate.py tests "$blood_test_output")
    nice -n 10 blood lint
    nice -n 10 blood build check.main -o ../check
)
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
# These mutations exercise coverage, multiplicity, exact text, dispatch and reasons.
mutations = {
    'removed': rows[1:],
    'duplicated': rows + rows[:1],
    'bit': [rows[0].replace('invalid', 'hnvalid', 1)] + rows[1:],
    'unknown': [rows[0].replace('InvalidInput', 'Unknown', 1)] + rows[1:],
    'missing': [row for row in rows if not row.startswith('NoValue\t')],
    'reason': [rows[0].replace('\tr\t', '\twrong reason\t')] + rows[1:],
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
# Exercise deletion, duplication and one-bit corruption at every individual row.
with tempfile.TemporaryDirectory(dir=table.parent) as directory:
    path = Path(directory).resolve() / 'damaged.tsv'
    for index, row in enumerate(rows):
        for damaged in (rows[:index] + rows[index + 1:], rows + [row],
                        rows[:index] + [row.replace(':', ';', 1)] + rows[index + 1:]):
            path.write_text(''.join(damaged))
            result = replay(path)
            if result.returncode == 0 or not (result.stdout + result.stderr).splitlines()[-1].startswith(prefix):
                raise SystemExit(f'row {index}: damaged table accepted')
print('Blood replay: coverage, multiplicity, dispatch and reasons checked')
PY
