// Package test: node --test wasm/tests/package.mjs (after wasm/build-npm.sh).
// Packs wasm/js, installs the tarball offline into a temporary folder, imports @ricemath/expmath from
// there, and checks load() and load(bytes) against the recorded fixture results.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, existsSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm/js');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'pipe'] });

test('package.json is publishable and matches the crate version', () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/expmath');
  const version = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"/m)?.[1];
  assert.equal(pkg.version, version);
  for (const f of ['expmath.js', 'expmath.d.ts', 'forms.js', 'forms.d.ts', 'expmath.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(pkg.files.includes(f), `files lists ${f}`);
  }
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('package.json repository, homepage, bugs and version name the GitHub repository', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = cargo.match(/^repository = "([^"]+)"/m)?.[1];
  assert.ok(repo, 'Cargo.toml repository is set');
  assert.equal(pkg.repository.url, `git+${repo}.git`, 'repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage?.startsWith(repo), 'homepage must start with the Cargo.toml repository');
  assert.ok(pkg.bugs?.url?.startsWith(repo), 'bugs.url must start with the Cargo.toml repository');
  assert.equal(pkg.version, cargo.match(/^version = "([^"]+)"/m)?.[1], 'version must equal the Cargo.toml version');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'keywords must be a non-empty list');
});

test('build-npm.sh output is staged and git-ignored', () => {
  for (const f of ['expmath.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(js, f)), `wasm/js/${f} missing: run wasm/build-npm.sh first`);
    assert.equal(run('git', ['-C', root, 'check-ignore', `wasm/js/${f}`]).trim(), `wasm/js/${f}`);
  }
  assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(readFileSync(join(js, 'expmath.wasm')))), []);
});

test('no file of the packed tarball names the old repository ricemath-expmath-rust', () => {
  const dir = mkdtempSync(join(tmpdir(), 'expmath-npm-old-'));
  const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', dir], js));
  const unpacked = join(dir, 'unpacked');
  mkdirSync(unpacked);
  run('tar', ['-xzf', join(dir, packed.filename), '-C', unpacked]);
  for (const f of packed.files.map(x => x.path)) {
    const text = readFileSync(join(unpacked, 'package', f), 'latin1');
    assert.ok(!text.includes('ricemath-expmath-rust'), `tarball file ${f} names ricemath-expmath-rust`);
  }
});

test('npm pack tarball installs offline and load() works with and without bytes', () => {
  const dir = mkdtempSync(join(tmpdir(), 'expmath-npm-'));
  const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', dir], js));
  const listed = packed.files.map(f => f.path).sort();
  assert.deepEqual(listed, [...pkg.files, 'package.json'].sort(), 'tarball holds exactly the files list');
  const app = join(dir, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"name":"probe","private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(dir, packed.filename)], app);
  // One recorded result of the pell function (u -> x:u y:u), made by the fixture_results example.
  const rustup = join(homedir(), '.cargo/bin/cargo');
  const results = run(process.env.CARGO ?? (existsSync(rustup) ? rustup : 'cargo'), ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-expmath-wasm', '--example', 'fixture_results'], root);
  writeFileSync(join(app, 'probe.mjs'), `
import { readFile } from 'node:fs/promises';
import { load } from '@ricemath/expmath';
const a = await load();
const b = await load(await readFile(new URL('./node_modules/@ricemath/expmath/expmath.wasm', import.meta.url)));
const lines = (await readFile(process.argv[2], 'utf8')).split('\\n');
const pell = a.functionNames.indexOf('pell');
const row = lines.map(l => l.split('\\t')).find(r => r[0] === 'R' && r[1] === 'f64' && Number(r[2]) === pell && r[6] === '0');
// Each slot is the 64-bit pattern in hexadecimal, as wasm/tests/replay.mjs reads it.
const n = BigInt('0x' + row[4]);
const x = a.f64.pell(n), y = b.f64.pell(n);
console.log(JSON.stringify({ version: a.version, same: b.version === a.version, label: row[3],
  got: [x.x, x.y, y.x, y.y].map(String), want: row[5].split(',').map(s => String(BigInt('0x' + s))) }));
`);
  writeFileSync(join(dir, 'results.tsv'), results);
  const out = JSON.parse(run('node', [join(app, 'probe.mjs'), join(dir, 'results.tsv')], app));
  assert.ok(out.same);
  assert.equal(out.version, pkg.version);
  assert.deepEqual(out.got, [...out.want, ...out.want], `pell row ${out.label}`);
});
