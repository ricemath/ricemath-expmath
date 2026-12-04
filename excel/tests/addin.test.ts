import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "../..");
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "expmath-addin-"));
  cpSync(join(root, "excel"), join(dir, "excel"), { recursive: true });
  cpSync(join(root, "wasm/js"), join(dir, "wasm/js"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    cwd: dir,
    encoding: "utf8",
    timeout: 15000,
  });
}
function change(dir: string, file: string, from: string, to: string): void {
  const path = join(dir, "excel", file);
  writeFileSync(path, readFileSync(path, "utf8").replace(from, to));
}
await test("Given JSDoc, when checked, then all 27 functions match and drift names CF_TERMS", (): void => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const dir = sandbox();
  change(dir, "src/functions.ts", "@param x Unitless finite real:", "@param x Changed real:");
  const saved = readFileSync(join(dir, "excel/generated/functions.json"));
  const result = run(dir, "functions-json", "--check");
  assert.deepEqual(readFileSync(join(dir, "excel/generated/functions.json")), saved);
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /CF_TERMS.*line/u);
  for (const from of [
    "Expand the exact binary value as a simple continued fraction.",
    "Changed real: zero or 2^-62 <= |x| < 2^62.",
  ]) {
    const text = readFileSync(join(dir, "excel/src/functions.ts"), "utf8");
    writeFileSync(join(dir, "excel/src/functions.ts"), text.replace(from, ""));
    assert.match(String(run(dir, "functions-json").stderr), /CF_TERMS/u);
    writeFileSync(join(dir, "excel/src/functions.ts"), text);
  }
});
await test("Given manifest, when checked, then bad namespace, missing resource and malformed XML fail", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [from, to] of [
    [
      'id="Functions.Namespace" DefaultValue="EXPMATH"',
      'id="Functions.Namespace" DefaultValue="WRONG"',
    ],
    ["functions.json", "missing.json"],
    ["</OfficeApp>", "</Broken>"],
  ]) {
    assert.ok(from && to);
    const dir = sandbox();
    change(dir, "manifest.xml", from, to);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given metadata, when registration map is read, then every id occurs exactly once", (): void => {
  const metadata = JSON.parse(
    readFileSync(join(root, "excel/generated/functions.json"), "utf8"),
  ) as { functions: { id: string }[] };
  const source = readFileSync(join(root, "excel/src/register.ts"), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_]+): functions\./gmu)].map(
    (m): string | undefined => m[1],
  );
  assert.equal(metadata.functions.length, 27);
  assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
});
await test("Given build inputs, when built, then browser imports and manifest resources exist", (): void => {
  const dir = sandbox();
  const wasm = join(root, "target/wasm/ricemath_expmath_wasm.wasm");
  if (existsSync(wasm))
    cpSync(join(root, "target/wasm"), join(dir, "target/wasm"), { recursive: true });
  const result = run(dir, "build", "dist");
  assert.equal(result.status, 0, String(result.stderr));
  for (const file of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "wasm/js/expmath.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(readFileSync(join(dir, "dist", file)).length);
  }
  if (existsSync(wasm))
    assert.deepEqual(
      readFileSync(join(dir, "dist/excel/src/ricemath_expmath_wasm.wasm")),
      readFileSync(wasm),
    );
  else assert.match(String(result.stdout), /SKIPPED: wasm module/u);
  change(dir, "manifest.xml", "functions.json", "missing.json");
  assert.notEqual(run(dir, "build", "bad-dist").status, 0);
});
