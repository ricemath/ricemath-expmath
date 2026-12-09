// README test: node --test wasm/tests/readme.mjs (after the WebAssembly build step of tools/gate.sh).
// Runs the first "## Example (Node)" block of wasm/js/README.md on a copy of the package installed in a
// temporary node_modules folder, and compares its output with the "// ->" comments of the block.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm/js');
const readme = readFileSync(join(js, 'README.md'), 'utf8');

const SECTIONS = ['# @ricemath/expmath', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

test('sections are in the order of the row', () => {
  const found = readme.split('\n').filter(l => /^#{1,2} /.test(l));
  assert.deepEqual(found, SECTIONS);
});

test('every link is absolute https and no line names the old repository', () => {
  readme.split('\n').forEach((line, i) => {
    assert.ok(!line.includes('ricemath-expmath-rust'), `README.md line ${i + 1} names ricemath-expmath-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|<([a-z]+:[^>]*)>|\b[a-z]+:\/\/[^\s)>]*/g)) {
      const url = m[1] ?? m[2] ?? m[0];
      assert.ok(url.startsWith('https://'), `README.md line ${i + 1}: link ${url} does not start with https://`);
    }
  });
});

test('the first Node example runs on the built package and prints its commented output', () => {
  const section = readme.split('## Example (Node)\n')[1];
  assert.ok(section, 'section Example (Node) exists');
  const code = section.match(/```js\n([\s\S]*?)```/)?.[1];
  assert.ok(code, 'the section has a js block');
  const want = [...code.matchAll(/\/\/ -> (.*)$/gm)].map(m => m[1]);
  assert.ok(want.length >= 2, 'the block gives expected output in comments');
  const wasm = [join(js, 'expmath.wasm'), join(root, 'target/wasm/ricemath_expmath_wasm.wasm')].find(existsSync);
  assert.ok(wasm, 'built .wasm file missing: run wasm/build-npm.sh or the gate build step');
  const dir = mkdtempSync(join(tmpdir(), 'expmath-readme-'));
  const pkgDir = join(dir, 'node_modules/@ricemath/expmath');
  mkdirSync(pkgDir, { recursive: true });
  for (const f of ['expmath.js', 'expmath.d.ts', 'package.json']) copyFileSync(join(js, f), join(pkgDir, f));
  copyFileSync(wasm, join(pkgDir, 'expmath.wasm'));
  writeFileSync(join(dir, 'package.json'), '{"name":"probe","private":true,"type":"module"}\n');
  writeFileSync(join(dir, 'example.mjs'), code);
  const out = execFileSync('node', ['example.mjs'], { cwd: dir, encoding: 'utf8' });
  assert.deepEqual(out.trimEnd().split('\n'), want);
});
