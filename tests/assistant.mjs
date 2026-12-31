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
