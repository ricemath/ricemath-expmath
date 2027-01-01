// Run with node --test wasm/tests/readme.mjs after the WebAssembly build.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import '../../capi/tests/pages.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm/js');
const readme = readFileSync(join(js, 'README.md'), 'utf8');

test('Given each user page, When read, Then sections, links and function contracts are complete', () => {
  const declarations = readFileSync(join(js, 'expmath.d.ts'), 'utf8');
  const reference = readFileSync(join(root, 'docs/pages/functions.md'), 'utf8');
  const names = [...declarations.split('export interface Functions {')[1].split('export type Expmath')[0].matchAll(/^  (\w+)\([^\n]+;/gm)].map(m => m[1]);
  names.push('load');
  for (const [path, functions] of [
    ['wasm/js/README.md', names],
    ['docs/c-api.md', [...readFileSync(join(root, 'capi/include/ricemath_expmath.h'), 'utf8')
      .matchAll(/^(?:int32_t |const char \*)(rm_expmath_\w+)\(/gm)]
      .map(m => m[1]).filter(n => !['_f32', '_ratio', '_i64'].some(ending => n.endsWith(ending))).map(n => n.replace('rm_expmath_', ''))],
  ]) {
    const text = readFileSync(join(root, path), 'utf8');
    const sections = ['Install', 'Quick start', 'Functions', 'Errors', 'Number types', 'Accuracy', 'Release notes', 'Help', 'Technical notes'];
    let previous = 0;
    for (const name of sections) {
      const at = text.indexOf(`\n## ${name}\n`);
      assert.ok(at > previous, `${path}: order of ${name}`);
      previous = at;
    }
    assert.ok(text.indexOf('**Languages:**') < text.indexOf('\n## Install'));
    assert.ok(text.endsWith('<!-- user-page -->\n'));
    for (const name of functions) {
      const section = text.split(`### ${name}\n`)[1]?.split(/\n#{2,3} /)[0];
      assert.ok(section, `${path}: section ${name}`);
      for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
        assert.ok(section.includes(`**${label}:**`), `${path}: ${name}: ${label}`);
      }
      const mathName = name.replace(/[A-Z]/g, letter => `_${letter.toLowerCase()}`);
      const plain = reference.split(`### ${mathName}\n`)[1]?.match(/\*\*In plain words:\*\* (.*)/)?.[1];
      if (plain) assert.ok(section.includes(plain), `${path}: shared words for ${name}`);
      assert.match(section, /\| Name \| Type \| Unit \| Meaning \| Limits \|/);
      assert.match(section, /```(?:js|c)\n[\s\S]+?```\n\n```text\n[\s\S]+?```/);
      assert.ok(text.includes(`](#${name.toLowerCase()})`), `${name}: index link`);
    }
    for (const m of text.matchAll(/\]\(([^)]+)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `${path}: ${m[1]}`);
    }
    assert.ok(text.includes('https://github.com/ricemath/ricemath-expmath/issues'));
    assert.ok(!text.includes('ricemath-expmath-rust'), `${path}: obsolete repository name`);
  }
  const cPage = readFileSync(join(root, 'docs/c-api.md'), 'utf8');
  for (const declaration of readFileSync(join(root, 'capi/include/ricemath_expmath.h'), 'utf8')
    .matchAll(/^(?:int32_t |const char \*)rm_expmath_\w+\([^;]*;/gm)) {
    assert.ok(cPage.includes(declaration[0]), `missing declaration ${declaration[0]}`);
  }
});

test('Given JavaScript examples, When run through the package, Then every printed result matches', () => {
  const wasm = [join(js, 'expmath.wasm'), join(root, 'target/wasm32-unknown-unknown/release/ricemath_expmath_wasm.wasm')].find(existsSync);
  assert.ok(wasm, 'build the WebAssembly module first');
  const dir = mkdtempSync(join(tmpdir(), 'expmath-pages-'));
  const pkgDir = join(dir, 'node_modules/@ricemath/expmath');
  mkdirSync(pkgDir, { recursive: true });
  for (const f of ['expmath.js', 'expmath.d.ts', 'forms.js', 'forms.d.ts', 'package.json']) copyFileSync(join(js, f), join(pkgDir, f));
  copyFileSync(wasm, join(pkgDir, 'expmath.wasm'));
  const codeBlocks = [...readme.matchAll(/```js\n((?:(?!```)[\s\S])*)```/g)];
  const blocks = [...readme.matchAll(/```js\n((?:(?!```)[\s\S])*)```\n\n```text\n((?:(?!```)[\s\S])*)```/g)];
  assert.equal(blocks.length, codeBlocks.length, 'each JavaScript block has a paired output');
  assert.ok(blocks.length >= 32, 'all examples have output blocks');
  for (const [i, block] of blocks.entries()) {
    const browser = block[1].includes("fetch('/assets/expmath.wasm')");
    const setup = browser ? `import { readFile } from 'node:fs/promises';
globalThis.fetch = async () => new Response(await readFile(${JSON.stringify(wasm)}));\n` : '';
    const shared = block[1].includes('import ') ? '' : "import { load, ExpmathError } from '@ricemath/expmath';\nconst m = await load();\n";
    writeFileSync(join(dir, 'example.mjs'), setup + shared + block[1]);
    const output = execFileSync('node', ['example.mjs'], { cwd: dir, encoding: 'utf8', timeout: 5000 });
    assert.equal(output, block[2], `JavaScript example ${i + 1}`);
  }
});
