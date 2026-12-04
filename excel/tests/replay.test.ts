import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/expmath.js";
import { setEngine } from "../src/engine.ts";
import * as custom from "../src/functions.ts";
import { bits, decode, fixtures, results, split } from "./lib/fixtures.ts";
type Input = number | string | (number | string)[][];
const formats =
  "nn I I nI nI nnI nnI nnnII nnnN nnNN N N N inN ninn ninN un u iiun u un uin uuu inn inin nn nn";
const orders =
  "01 0LL 0 10 10 201 201 3042 3012 230 0L 0L 0L 201L 0123 0312L 01 0 0123 0 01 012 012 012 0123 01 01";
const outputs = "nnI I n nI nI nI nI I N n N N N nI I I inI I nnI I I nI I inin in in in";
function bindings(members: string[], bound: object): void {
  for (const member of members.filter((name: string): boolean => name !== "call")) {
    const name = member.replace(/[A-Z]/gu, (s: string): string => `_${s.toLowerCase()}`);
    assert.equal(typeof Reflect.get(bound, name), "function", `missing adapter: ${member}`);
  }
}
await test("missing adapters name their wrapper member", (): void => {
  assert.throws((): void => {
    bindings(["pellGeneralNext"], {});
  }, /pellGeneralNext/u);
});
function inputs(f: number, slots: string[]): Input[] {
  let cursor = 0;
  const args = Array.from(formats.split(" ")[f] ?? "").map((kind: string, i: number): Input => {
    const take = (): number | string => decode(slots[cursor++] ?? "", kind.toLowerCase());
    if (kind === kind.toLowerCase()) return take();
    let count = slots.length - cursor;
    if (f === 7 && i === 3) count -= Number(decode(slots[1] ?? ""));
    if (f === 9 && i === 2) count = Number(decode(slots[1] ?? ""));
    return [Array.from({ length: count }, take)];
  });
  const range = args.find(Array.isArray);
  const length = Array.isArray(range) ? range.flat().length : 0;
  return Array.from(orders.split(" ")[f] ?? "").map((key: string): Input =>
    key === "L" ? length + Number(f === 15) : (args[Number(key)] ?? 0),
  );
}
function sameBits(result: unknown, f: number, output: string, label: string): void {
  const list = [7, 10, 11, 12, 14, 15].includes(f);
  if (Array.isArray(result))
    assert.ok(
      list
        ? result.every((r: unknown): boolean => Array.isArray(r) && r.length === 1)
        : result.length === 1,
      label,
    );
  const cells = (Array.isArray(result) ? result.flat() : [result]) as (number | boolean | string)[];
  const kinds = outputs.split(" ")[f] ?? "";
  const actual = cells.map((v: number | boolean | string, i: number): string =>
    bits(v, (kinds[i] ?? kinds.at(-1) ?? "n").toLowerCase() === "n" ? "n" : "i"),
  );
  assert.deepEqual(actual, split(output), label);
}
await test("all f64 members and fixture results replay through documented custom functions", async (): Promise<void> => {
  const records = await results();
  const path = process.env.RICEMATH_EXPMATH_WASM;
  assert.ok(path, "RICEMATH_EXPMATH_WASM must name the wasm module");
  const wrapper = await load(await readFile(path));
  setEngine(wrapper);
  bindings(Object.keys(wrapper.f64), custom);
  assert.deepEqual(Object.keys(custom).sort(), [...wrapper.functionNames].sort());
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = Array.from(
    source.matchAll(/@customfunction ([A-Z_]+)/gu),
    (m: RegExpMatchArray): string | undefined => m[1],
  );
  assert.deepEqual(
    ids.sort(),
    wrapper.functionNames.map((s: string): string => s.toUpperCase()).sort(),
  );
  const remaining = await fixtures();
  const seen = new Set<string>();
  let count = 0,
    textRows = 0;
  for (const row of records) {
    const [tag, precision, number, label, input, output, status] = row;
    if (tag === "S") {
      assert.ok(remaining.delete(precision), `unknown omission ${precision}`);
      continue;
    }
    const id = label.split(":").slice(0, 2).join(":");
    const fixture = remaining.get(id);
    assert.ok(fixture, `missing or duplicate fixture ${id}`);
    remaining.delete(id);
    if (precision !== "f64") continue;
    const f = Number(number),
      name = wrapper.functionNames[f] ?? "";
    assert.equal(name, fixture[0]);
    const fn = Reflect.get(custom, name) as (...args: Input[]) => unknown;
    const args = inputs(f, split(input));
    const large = (v: number | string): boolean =>
      typeof v === "string" && !Number.isSafeInteger(Number(v));
    if (args.flat(2).some(large)) textRows++;
    const invoke = (): unknown => fn(...args);
    if (Number(status)) assert.throws(invoke, /#NUM!/u, label);
    else sameBits(invoke(), f, output, label);
    count++;
    seen.add(name);
  }
  assert.equal(remaining.size, 0, "every fixture is accounted for");
  assert.equal(seen.size, wrapper.functionNames.length);
  assert.ok(textRows >= 33, "large i64/u64 inputs replay through digit text");
  console.log(
    `Excel replay: ${String(count)} f64 rows with equal bits; ${String(textRows)} use large integer text; 0 unbound rows`,
  );
});
await test("integer text and independent output lengths are validated", (): void => {
  for (const value of ["1.5", "1e2", " 2", "", "18446744073709551616", -1, Infinity, NaN, 1.5])
    assert.throws((): unknown => custom.pell(value), /#NUM!/u);
  assert.throws((): unknown => custom.cf_value([["9223372036854775808"]]), /#NUM!.*terms/u);
  assert.throws((): unknown => custom.pslq([[1, 2]], 10, 1, 1), /#NUM!.*rel/u);
  assert.throws((): unknown => custom.identify_linear(1, [[1]], 10, 1, 1), /#NUM!.*coeffs/u);
  for (const fn of [custom.series_reciprocal, custom.series_exp, custom.series_log]) {
    assert.throws((): unknown => fn([[1]], 2), /#NUM!.*f/u);
    assert.throws((): unknown => fn([[1]], 0), /#NUM!.*out/u);
    assert.deepEqual(fn([[1, NaN]], 1), fn([[1]], 1));
  }
  assert.deepEqual(custom.pell("2"), custom.pell(2));
});
