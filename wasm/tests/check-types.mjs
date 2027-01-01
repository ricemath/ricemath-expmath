import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import * as api from '../js/expmath.js';
const source = await readFile(new URL('../js/expmath.js', import.meta.url), 'utf8');
const types = await readFile(new URL('../js/expmath.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
const names = text => [...text.matchAll(/export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/g)].map(m => m[1]).sort();
assert.doesNotMatch(source + types, /export\s*(?:\{|default\b)/);
assert.deepEqual(names(source), Object.keys(api).sort());
assert.deepEqual(names(types), Object.keys(api).sort());
assert.equal(pkg.private, undefined);
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0);
}
const m = await api.load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_expmath_wasm.wasm'));
const body = types.match(/export interface Functions\s*\{([\s\S]*?)\n\}/)?.[1];
assert.ok(body, 'Functions declaration');
const members = [...body.matchAll(/^\s+(\w+)\(/gm)].map(m => m[1]).sort();
assert.deepEqual(members, Object.keys(m.f64).sort());
assert.deepEqual(members, Object.keys(m.f32).sort());
assert.equal(members.length, m.functionNames.length + 1);
console.log(`types check: ${names(source).length} value exports, ${members.length} Functions members`);

for (const [name, value] of Object.entries(api.STATUS)) {
  assert.match(types, new RegExp(`\\b${name}: ${value}\\b`), `declared status ${name}`);
}
for (const field of ['status', 'code', 'input', 'reason']) {
  assert.match(types, new RegExp(`\\b${field}: ${field === 'status' ? 'number' : 'string'};`));
}
