import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { ExpmathError, load, STATUS } from "../../wasm/js/expmath.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { cf_terms, cf_value, convergents, lll_reduce } from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /initialized/u);
});
const path = process.env.RICEMATH_EXPMATH_WASM;
assert.ok(path, "RICEMATH_EXPMATH_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

await test("four adapters preserve wrapper values and field order", (): void => {
  const cf = wrapper.f64.cfTerms(Math.PI, 4);
  assert.deepEqual(cf_terms(Math.PI, 4), [[cf.n, cf.complete, ...cf.terms.map(Number)]]);
  const terms = [
    [3, 7],
    [15, 1],
  ];
  const cv = wrapper.f64.convergents(terms.flat().map(BigInt));
  assert.deepEqual(convergents(terms, 4, 4), [[...cv.p.map(Number), ...cv.q.map(Number)]]);
  const expected = wrapper.f64.cfValue(terms.flat().map(BigInt));
  const bits = (value: number): bigint => {
    const bytes = new DataView(new ArrayBuffer(8));
    bytes.setFloat64(0, value);
    return bytes.getBigUint64(0);
  };
  assert.equal(bits(cf_value(terms)), bits(expected));
  const basis = [
    [1, 1],
    [1, 0],
  ];
  const reduced = wrapper.f64.lllReduce(2, basis.flat().map(BigInt));
  assert.deepEqual(lll_reduce(basis, 2), [[reduced.swaps, ...reduced.basis.map(Number)]]);
});

await test("invalid inputs name the input and map to NUM", (): void => {
  for (const fn of [
    (): unknown => cf_terms(NaN, 4),
    (): unknown => cf_terms(1, 1.5),
    (): unknown => cf_value([[Infinity]]),
    (): unknown => convergents([[1]], 0, 1),
    (): unknown => lll_reduce([[1]], 9),
  ])
    assert.throws(fn, /#NUM!.*(?:x|terms|p|dim)/u);
  assert.throws((): unknown => cf_terms(2 ** 62, 4), /#NUM!.*x/u);
  assert.throws((): unknown => cf_value([[2 ** 63]]), /#NUM!.*terms/u);
  assert.deepEqual(convergents([[2 ** 53, 1]], 2, 2), [
    [String(2 ** 53), "9007199254740993", 1, 1],
  ]);
});

await test("error factory receives mapped codes; unrelated exceptions pass through", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new ExpmathError(STATUS.PANIC, "panic", "", "failure");
      }),
    /#VALUE!.*failure/u,
  );
  const other = new Error("unrelated");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw other;
      }),
    other,
  );
});

await test("Office error factories may return structured error objects", (): void => {
  const officeError = { code: "#NUM!", message: "invalid x" };
  setErrorFactory((): object => officeError);
  assert.throws(
    (): unknown => cf_terms(NaN, 1),
    (error: unknown): boolean => error === officeError,
  );
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const lint = await readFile(new URL("../../tools/lint.sh", import.meta.url), "utf8");
const excelLint = lint.slice(lint.indexOf("lint_excel() {"), lint.indexOf("lint_xll() {"));
await test("Given missing Excel tools, when prerequisites run, then the gate fails before builds", (): void => {
  const helpers = gate.slice(gate.indexOf("require_tools() {"), gate.indexOf("\nrequire_tool() {"));
  const prerequisites = gate.slice(
    gate.indexOf("\nrequire_tools c++"),
    gate.indexOf("\n# A review names"),
  );
  assert.ok(helpers.startsWith("require_tools() {"));
  for (const tool of ["tsc", "eslint", "prettier", "node"]) {
    assert.ok(prerequisites.split(/\s+/u).includes(tool), `${tool} must be a prerequisite`);
    const result = spawnSync(
      "/bin/bash",
      [
        "-c",
        `set -euo pipefail
command() { return 1; }
JS_TOOLS=
${helpers}
require_tools ${tool}
echo 'unexpected build'`,
      ],
      { encoding: "utf8" },
    );
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`));
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected build/u);
  }
});
await test("gate rejects lint exceptions without a rule or reason and reports the line", (): void => {
  const check = /awk '([\s\S]*?)' "\$file"/u.exec(excelLint)?.[1];
  assert.ok(check);
  const directive = "// eslint-" + "disable-next-line";
  for (const text of [
    directive,
    `${directive} some-rule`,
    `${directive} -- reason`,
    `${directive} / -- reason`,
    `${directive} some-rule --   `,
  ]) {
    const result: SpawnSyncReturns<string> = spawnSync("awk", [check], {
      input: text,
      encoding: "utf8",
    });
    assert.equal(result.status, 1);
    assert.match(result.stdout, /-:1:.*named rule/u);
  }
  for (const rule of ["some-rule", "@typescript-eslint/only-throw-error"]) {
    assert.equal(
      spawnSync("awk", [check], {
        input: `${directive} ${rule} -- required reason`,
        encoding: "utf8",
      }).status,
      0,
    );
  }
});

await test("Given Excel lint tools, when one fails, then later checks do not run", (): void => {
  const expected = ["tsc", "tsc", "eslint", "prettier"];
  for (const failure of ["", "tsc", "eslint", "prettier"]) {
    const result = spawnSync(
      "/bin/sh",
      [
        "-c",
        `
failure=$1
files() { :; }
tsc() { echo tsc; [ tsc != "$failure" ]; }
eslint() { echo eslint; [ eslint != "$failure" ]; }
prettier() { echo prettier; [ prettier != "$failure" ]; }
JS_TOOLS=unused
${excelLint}
lint_excel`,
        "excel-lint-test",
        failure,
      ],
      { encoding: "utf8" },
    );
    const end = failure ? expected.indexOf(failure) + 1 : expected.length;
    assert.equal(result.status, failure ? 1 : 0, result.stderr);
    assert.deepEqual(result.stdout.trim().split("\n"), expected.slice(0, end));
  }
});

await test("Given integer bounds, when adapters run, then invalid scalars name their input", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const value of [NaN, Infinity, -Infinity, -1, 0, 1.5, 16777215]) {
    assert.throws((): unknown => cf_terms(1, value), /#NUM!.*terms/u);
  }
  for (const value of [NaN, Infinity, -Infinity, 0, 1.5, 9]) {
    assert.throws((): unknown => lll_reduce([[1]], value), /#NUM!.*dim/u);
  }
  assert.throws((): unknown => convergents([[1]], 1, 0), /#NUM!.*q/u);
  for (const terms of [[], [[1, 0]], [[1.5]], [[-(2 ** 63) - 2048]]]) {
    assert.throws((): unknown => cf_value(terms), /#NUM!.*terms/u);
  }
  assert.throws((): unknown => lll_reduce([[0]], 1), /#NUM!/u);
  assert.throws((): unknown => lll_reduce([[2 ** 20 + 1]], 1), /#NUM!.*basis/u);
});

await test("Given wrapper errors, when mapped, then every kind preserves its input and reason", (): void => {
  for (const [kind, code] of [
    [STATUS.INVALID_INPUT, "#NUM!"],
    [STATUS.NO_VALUE, "#NUM!"],
    [STATUS.NULL_POINTER, "#VALUE!"],
    [STATUS.PANIC, "#VALUE!"],
    [STATUS.UNKNOWN_ERROR, "#VALUE!"],
    [STATUS.BAD_CALL, "#VALUE!"],
  ] as const) {
    const mapped = { code, message: "terms: rejected" };
    setErrorFactory((actualCode, message): object => {
      assert.equal(actualCode, code);
      assert.equal(message, mapped.message);
      return mapped;
    });
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new ExpmathError(kind + 256 * 3, "kind", "terms", "rejected");
        }),
      (error: unknown): boolean => error === mapped,
    );
  }
  for (const thrown of [new TypeError("type"), new WebAssembly.RuntimeError("trap"), null, 7]) {
    assert.throws(
      (): unknown =>
        call((): never => {
          // eslint-disable-next-line @typescript-eslint/only-throw-error -- Verify primitive exceptions pass through unchanged.
          throw thrown;
        }),
      (error: unknown): boolean => error === thrown,
    );
  }
  assert.equal(
    call((): number => 42),
    42,
  );
});

await test("Given multiple invalid inputs, when adapters run, then Rust input order is preserved", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  assert.throws((): unknown => cf_terms(NaN, 0), /#NUM!: x:/u);
  assert.throws((): unknown => cf_terms(Infinity, 1.5), /#NUM!: x:/u);
  assert.throws((): unknown => convergents([], 1, 1), /#NUM!: terms:/u);
  assert.throws((): unknown => convergents([[1, 0]], 0, 0), /#NUM!: terms:/u);
  assert.throws((): unknown => convergents([[1, -1]], 0, 0), /#NUM!: terms:/u);
  assert.throws((): unknown => convergents([[1, 2]], 0, 0), /#NUM!: p:/u);
  assert.throws((): unknown => convergents([[1, 2]], 2, 0), /#NUM!: q:/u);
});
