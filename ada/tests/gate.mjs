import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const root = resolve(import.meta.dirname, '../..');
const script = join(root, 'ada/gate.sh');

test('Given no gprbuild, when the Ada gate runs, then all five steps skip successfully', () => {
  const bin = mkdtempSync(join(tmpdir(), 'expmath-ada-'));
  try {
    const result = spawnSync('/bin/bash', [script], {
      cwd: root, env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.trim().split('\n'), [
      'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
      'SKIPPED: gnatprove', 'SKIPPED: AUnit',
    ]);
    assert.equal(result.stderr, '');
  } finally {
    rmSync(bin, { recursive: true, force: true });
  }
});

test('Given crate metadata, when versions and license are read, then Ada matches Rust', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const alire = readFileSync(join(root, 'ada/alire.toml'), 'utf8');
  const version = cargo.match(/^version = "([^"]+)"/m)[1];
  assert.equal(alire.match(/^version = "([^"]+)"/m)[1], version);
  const spec = readFileSync(join(root, 'ada/src/ricemath_expmath.ads'), 'utf8');
  assert.equal(spec.match(/Version\s*: constant String := "([^"]+)"/)[1], version);
  assert.match(alire, /^licenses = "MIT OR Apache-2.0"$/m);
});

test('Given a gate run, when tracked Ada paths are inspected, then no build files exist', () => {
  const result = spawnSync('git', ['ls-files', '--others', '--exclude-standard', 'ada'], {
    cwd: root, encoding: 'utf8', timeout: 5000,
  });
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /\.(?:o|ali|a|bexch|lexch|cgpr|spark|stdout|stderr)$/m);
});
