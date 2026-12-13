// Page test: node --test capi/tests/page_examples.mjs (after the C library build step of tools/gate.sh).
// Compiles each C example of docs/c-api.md, runs it and compares its output with the text block after it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const page = readFileSync(join(root, 'docs/c-api.md'), 'utf8');
const dir = mkdtempSync(join(tmpdir(), 'expmath-capi-page-'));

const HEAD = '#include <stdio.h>\n#include <inttypes.h>\n#include "ricemath_expmath.h"\nint main(void) {\n' +
  'rm_expmath_error_detail detail;\nint32_t rc;\n';

function blocks(text) {
  return [...text.matchAll(/^( *)```(\w+)\n([\s\S]*?)^\1```$/gm)].map(m => ({
    lang: m[2], code: m[3].split('\n').map(l => l.slice(m[1].length)).join('\n'),
  }));
}

function section(name) {
  return page.split(`\n## ${name}\n`)[1].split('\n## ')[0];
}

function runC(source) {
  writeFileSync(join(dir, 'e.c'), source);
  execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', join(root, 'capi/include'),
    join(dir, 'e.c'), join(root, 'target/release/libricemath_expmath_capi.a'), '-ldl', '-lpthread', '-lm',
    '-o', join(dir, 'e')]);
  return execFileSync(join(dir, 'e'), { encoding: 'utf8' }).trimEnd().split('\n');
}

function pairs(text) {
  const all = blocks(text);
  const out = [];
  all.forEach((b, i) => {
    if (b.lang !== 'c') return;
    const next = all[i + 1];
    assert.ok(next && next.lang === 'text', `a C example has no output block: ${b.code}`);
    out.push([b.code, next.code.trimEnd().split('\n')]);
  });
  return out;
}

test('each Quick start program compiles, runs and prints the text after it', () => {
  const list = pairs(section('Quick start'));
  assert.equal(list.length, 2, 'one program with a result and one with an error');
  for (const [code, want] of list) assert.deepEqual(runC(code), want);
});

test('the example of each function compiles, runs and prints the text after it', () => {
  const body = section('Functions');
  // The declarations of the Call lines are C blocks too; only the Example blocks are followed by a text block.
  const all = blocks(body);
  let count = 0;
  all.forEach((b, i) => {
    const next = all[i + 1];
    if (b.lang !== 'c' || !next || next.lang !== 'text') return;
    assert.deepEqual(runC(`${HEAD}${b.code}\nreturn 0;\n}\n`), next.code.trimEnd().split('\n'), b.code);
    count += 1;
  });
  const headings = (body.match(/^### `/gm) ?? []).length;
  assert.equal(count, headings, 'each function section has one example');
  assert.ok(count >= 29);
});

test('each function of the header has its own section with the parts of the form', () => {
  const header = readFileSync(join(root, 'capi/include/ricemath_expmath.h'), 'utf8');
  const names = [...header.matchAll(/^int32_t rm_expmath_(\w+)\(/gm)].map(m => m[1])
    .filter(n => !n.endsWith('_f32') && n !== 'error_kind');
  for (const n of names) assert.ok(page.includes(`### \`${n}\``), `no section for ${n}`);
  for (const key of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
    const have = (page.match(new RegExp(`^- \\*\\*${key}:\\*\\*`, 'gm')) ?? []).length;
    assert.equal(have, names.length, `${key} count`);
  }
});
