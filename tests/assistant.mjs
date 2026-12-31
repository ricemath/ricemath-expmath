import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import test from 'node:test';

const root = resolve(import.meta.dirname, '..');
const python = process.env.ASSISTANT_PYTHON || 'python3';
const env = { ...process.env, PYTHONPATH: resolve(root, 'python') };
const run = (...args) => execFileSync(python, args, { cwd: root, env, encoding: 'utf8', timeout: 50000 });

test('Given a missing public function, when checked, then it fails and names the function', () => {
  assert.match(run('tools/check_assistant.py', 'pyrmathexpmath', '--self-test'), /assistant: good/);
});
test('Given plain questions and examples, when checked, then search and stored results agree', () => {
  assert.match(run('tools/check_assistant.py', 'pyrmathexpmath'), /assistant: good/);
});
test('Given the package, when its resource is opened, then it equals the documented catalog', () => {
  const actual = run('-c', 'from importlib.resources import files; print(files("pyrmathexpmath").joinpath("assistant.json").read_text(encoding="utf-8"), end="")');
  assert.equal(actual, readFileSync(resolve(root, 'docs/assistant/functions.json'), 'utf8'));
});

test('Given an installed wheel, when its resource is opened, then it equals the documented catalog',
  { skip: !process.env.ASSISTANT_INSTALLED_PYTHON }, () => {
    const actual = execFileSync(process.env.ASSISTANT_INSTALLED_PYTHON, ['-I', '-c',
      'import pyrmathexpmath as p; from importlib.resources import files; assert "site-packages" in p.__file__; print(files("pyrmathexpmath").joinpath("assistant.json").read_text(encoding="utf-8"), end="")'],
      { cwd: root, encoding: 'utf8', timeout: 50000 });
    assert.equal(actual, readFileSync(resolve(root, 'docs/assistant/functions.json'), 'utf8'));
  });

test('Given mutable output lists, when examples repeat, then inputs stay intact and buffers agree', () => {
  assert.match(run('-c', `
import copy, importlib.util, json
from pathlib import Path
spec = importlib.util.spec_from_file_location("checker", "tools/check_assistant.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
import pyrmathexpmath as p
data = json.loads(Path(c.DATA).read_text())
functions = c.public(p)
assert len(functions) == 27 and "import_module" not in functions
before = copy.deepcopy(data)
assert not c.check(data, [line.split("\\t") for line in Path(c.QUESTIONS).read_text().splitlines()], functions)
assert data == before
entry = next(e for e in data["functions"] if e["function"] == "series_exp")
entry["example"]["written"]["out"][0] = 99
assert any("written buffer out" in error for error in c.check_entry(entry, functions, {"series"}))
print("buffers: good")
`), /buffers: good/);
});
