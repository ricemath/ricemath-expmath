// Imported by the gate's wasm/tests/readme.mjs run; compile all C page examples once.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));

test('Given C examples, When compiled and run, Then every printed result matches', () => {
  const page = readFileSync(join(root, 'docs/c-api.md'), 'utf8');
  const examples = [...page.matchAll(/```c\n((?:(?!```)[\s\S])*)```/g)]
    .filter(block => !block[1].trim().split('\n').every(line => /^(?:int32_t |const char \*)rm_expmath_\w+\([^;]*;$/.test(line)));
  const blocks = [...page.matchAll(/```c\n((?:(?!```)[\s\S])*)```\n\n```text\n((?:(?!```)[\s\S])*)```/g)];
  assert.equal(blocks.length, examples.length, 'each C example has a paired output');
  assert.ok(blocks.length >= 34, 'all C examples have output blocks');
  const dir = mkdtempSync(join(tmpdir(), 'expmath-c-page-'));
  const functions = blocks.map((block, i) => {
    const code = block[1].replace(/^#include .*$/gm, '').replace(/int main\(void\)/, `int example_${i}(void)`);
    return code.includes(`int example_${i}(void)`) ? code : `int example_${i}(void) {\n${code}\nreturn 0;\n}\n`;
  });
  const source = '#include "ricemath_expmath.h"\n#include <stdio.h>\n#include <inttypes.h>\n' + functions.join('\n') +
    `\nint main(void) {\n${blocks.map((_, i) => `if (example_${i}() != 0) return 1;\nputs("EXPMATH_PAGE_END");`).join('\n')}\nreturn 0;\n}\n`;
  writeFileSync(join(dir, 'examples.c'), source);
  execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', join(root, 'capi/include'),
    join(dir, 'examples.c'), join(root, 'target/release/libricemath_expmath_capi.a'), '-ldl', '-lpthread', '-lm', '-o', join(dir, 'examples')], { timeout: 10000 });
  const output = execFileSync(join(dir, 'examples'), { encoding: 'utf8', timeout: 5000 });
  const actual = output.split('EXPMATH_PAGE_END\n');
  assert.equal(actual.pop(), '');
  assert.deepEqual(actual, blocks.map(block => block[2]));
});
