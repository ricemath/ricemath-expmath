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

const SECTIONS = ['# @ricemath/expmath, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

test('sections are in the order of the row', () => {
  const found = readme.split('\n').filter(l => /^#{1,2} /.test(l));
  assert.deepEqual(found, SECTIONS);
});

test('every link is absolute https and no line names the old repository', () => {
  readme.split('\n').forEach((line, i) => {
    assert.ok(!line.includes('ricemath-expmath-rust'), `README.md line ${i + 1} names ricemath-expmath-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|<([a-z]+:[^>]*)>|\b[a-z]+:\/\/[^\s)>]*/g)) {
      const url = m[1] ?? m[2] ?? m[0];
      assert.ok(url.startsWith('https://') || url.startsWith('#'), `README.md line ${i + 1}: link ${url} is not https:// or a # link`);
    }
  });
});

// Fenced blocks of a text, with the language and the code. A block may be indented in a list.
function blocks(text) {
  return [...text.matchAll(/^( *)```(\w+)\n([\s\S]*?)^\1```$/gm)].map(m => ({
    lang: m[2], at: m.index, code: m[3].split('\n').map(l => l.slice(m[1].length)).join('\n'),
  }));
}

function installedPackage() {
  const wasm = [join(js, 'expmath.wasm'), join(root, 'target/wasm/ricemath_expmath_wasm.wasm')].find(existsSync);
  assert.ok(wasm, 'built .wasm file missing: run wasm/build-npm.sh or the gate build step');
  const dir = mkdtempSync(join(tmpdir(), 'expmath-readme-'));
  const pkgDir = join(dir, 'node_modules/@ricemath/expmath');
  mkdirSync(pkgDir, { recursive: true });
  for (const f of ['expmath.js', 'expmath.d.ts', 'package.json']) copyFileSync(join(js, f), join(pkgDir, f));
  copyFileSync(wasm, join(pkgDir, 'expmath.wasm'));
  writeFileSync(join(dir, 'package.json'), '{"name":"probe","private":true,"type":"module"}\n');
  return dir;
}

function run(dir, code) {
  writeFileSync(join(dir, 'example.mjs'), code);
  return execFileSync('node', ['example.mjs'], { cwd: dir, encoding: 'utf8' }).trimEnd().split('\n');
}

test('the Quick start programs run on the built package and print their commented output', () => {
  const section = readme.split('## Quick start\n')[1].split('\n## ')[0];
  const programs = blocks(section).filter(b => b.lang === 'js');
  assert.equal(programs.length, 2, 'one program with a result and one with an error');
  const dir = installedPackage();
  for (const { code } of programs) {
    const want = [...code.matchAll(/\/\/ -> (.*)$/gm)].map(m => m[1]);
    assert.ok(want.length >= 2, 'the block gives expected output in comments');
    assert.deepEqual(run(dir, code), want);
  }
});

test('the example of each function runs and prints the text that follows it', () => {
  const section = readme.split('\n## Functions\n')[1].split('\n## ')[0];
  const all = blocks(section);
  const dir = installedPackage();
  let count = 0;
  all.forEach((b, i) => {
    if (b.lang !== 'js') return;
    const next = all[i + 1];
    assert.ok(next && next.lang === 'text', `an example has no output block: ${b.code}`);
    const code = "import { load, ExpmathError } from '@ricemath/expmath';\nconst m = await load();\n" + b.code;
    assert.deepEqual(run(dir, code), next.code.trimEnd().split('\n'), b.code);
    count += 1;
  });
  const sections = (section.match(/^### `/gm) ?? []).length;
  assert.equal(count, sections, 'each function section has one example');
  assert.ok(count >= 26);
});

test('each function of the declarations has its own section', () => {
  const dts = readFileSync(join(js, 'expmath.d.ts'), 'utf8');
  const names = [...dts.matchAll(/^  (\w+)\(.*\): .+;$/gm)].map(m => m[1]).filter(n => n !== 'call');
  for (const n of names) assert.ok(readme.includes(`### \`${n}\``), `no section for ${n}`);
  for (const key of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
    const have = (readme.match(new RegExp(`^- \\*\\*${key}:\\*\\*`, 'gm')) ?? []).length;
    assert.equal(have, names.length, `${key} count`);
  }
});
