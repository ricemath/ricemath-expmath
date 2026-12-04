import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/expmath.js";
import { setEngine } from "../src/engine.ts";
import * as custom from "../src/functions.ts";
import { bits, decode, fixtures, results, split } from "./lib/fixtures.ts";

type Input = number | string | (number | string)[][];
const formats =
  "nn I I nI nI nnI nnI nnnII nnnN nnNN N N N inN ninn ninN un u iiun u un uin uuu inn inin nn nn".split(
    " ",
  );
function bindings(members: string[], bound: object): void {
  for (const member of members.filter((name: string): boolean => name !== "call")) {
    const name = member.replace(/[A-Z]/gu, (letter: string): string => `_${letter.toLowerCase()}`);
    assert.equal(
      typeof Reflect.get(bound, name),
      "function",
      `missing custom function for ${member}`,
    );
  }
}
await test("a missing adapter fails and names its wrapper member", (): void => {
  assert.throws((): void => {
    bindings(["pellGeneralNext"], {});
  }, /pellGeneralNext/u);
});
const outputs = "nnI I n nI nI nI nI I N n N N N nI I I inI I nnI I I nI I inin in in in".split(
  " ",
);
function inputs(f: number, slots: string[]): Input[] {
  let cursor = 0;
  const format = formats[f];
  assert.ok(format, "known function format");
  const args = Array.from(format).map((kind: string, index: number): Input => {
    if (kind === kind.toLowerCase()) return decode(slots[cursor++] ?? "", kind);
    let count = slots.length - cursor;
    if (f === 7 && index === 3) count -= Number(decode(slots[1] ?? ""));
    if (f === 9 && index === 2) count = Number(decode(slots[1] ?? ""));
    return [
      Array.from({ length: count }, (): number | string =>
        decode(slots[cursor++] ?? "", kind.toLowerCase()),
      ),
    ];
  });
  const [a = 0, b = 0, c = 0, d = 0, e = 0] = args;
  const length = (v: Input): number => (Array.isArray(v) ? v.flat().length : 0);
  switch (f) {
    case 1:
      return [a, length(a), length(a)];
    case 3:
    case 4:
      return [b, a];
    case 5:
    case 6:
      return [c, a, b];
    case 7:
      return [d, a, e, c];
    case 8:
      return [d, a, b, c];
    case 9:
      return [c, d, a];
    case 10:
    case 11:
    case 12:
      return [a, length(a)];
    case 13:
      return [c, a, b, length(c)];
    case 15:
      return [a, d, b, c, length(d) + 1];
    default:
      return args;
  }
}
async function documentation(names: readonly string[]): Promise<void> {
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction ([A-Z_]+)/gu)].map(
    (match: RegExpMatchArray): string | undefined => match[1],
  );
  assert.deepEqual(ids.sort(), names.map((name: string): string => name.toUpperCase()).sort());
}
function sameBits(result: unknown, f: number, output: string, label: string): void {
  if (Array.isArray(result)) {
    const list = [7, 10, 11, 12, 14, 15].includes(f);
    assert.ok(
      list
        ? result.every((r: unknown): boolean => Array.isArray(r) && r.length === 1)
        : result.length === 1,
      `spill shape ${label}`,
    );
  }
  const cells = (Array.isArray(result) ? result.flat() : [result]) as (number | boolean | string)[];
  const kinds = outputs[f] ?? "";
  assert.deepEqual(
    cells.map((value: number | boolean | string, i: number): string =>
      bits(value, (kinds[i] ?? kinds.at(-1) ?? "n").toLowerCase() === "n" ? "n" : "i"),
    ),
    split(output),
    label,
  );
}
await test("every f64 wrapper member has one custom function and every fixture result replays", async (): Promise<void> => {
  const records = await results();
  const path = process.env.RICEMATH_EXPMATH_WASM;
  assert.ok(path, "RICEMATH_EXPMATH_WASM must name the wasm module");
  const wrapper = await load(await readFile(path));
  setEngine(wrapper);
  bindings(Object.keys(wrapper.f64), custom);
  const remaining = await fixtures();
  const seen = new Set<string>();
  assert.deepEqual(Object.keys(custom).sort(), [...wrapper.functionNames].sort());
  await documentation(wrapper.functionNames);
  let textRows = 0;
  let count = 0;
  let total = 0;
  let end: number | undefined;
  for (const row of records) {
    const [tag, precision = "", number = "", label = "", input = "", output = "", status = ""] =
      row;
    assert.equal(end, undefined, "END must be last");
    if (tag?.startsWith("END ")) {
      end = Number(tag.slice(4));
      continue;
    }
    if (tag === "S") {
      assert.ok(remaining.delete(precision), `unknown omission ${precision}`);
      continue;
    }
    assert.equal(tag, "R");
    total++;
    const id = label.split(":").slice(0, 2).join(":");
    const fixture = remaining.get(id);
    assert.ok(fixture, `missing or duplicate fixture ${id}`);
    remaining.delete(id);
    if (precision !== "f64") continue;
    const f = Number(number);
    const name = wrapper.functionNames[f];
    assert.equal(name, fixture[0]);
    const fn: unknown = Reflect.get(custom, name ?? "");
    assert.equal(typeof fn, "function", `missing custom function ${name ?? "unknown"}`);
    const args = inputs(f, split(input));
    if (
      args
        .flat(2)
        .some(
          (value: number | string): boolean =>
            typeof value === "string" &&
            (BigInt(value) > BigInt(Number.MAX_SAFE_INTEGER) ||
              BigInt(value) < BigInt(Number.MIN_SAFE_INTEGER)),
        )
    )
      textRows++;
    const invoke = (): unknown =>
      Reflect.apply(fn as (...args: Input[]) => unknown, undefined, args);
    if (Number(status)) assert.throws(invoke, /#NUM!/u, label);
    else sameBits(invoke(), f, output, label);
    count++;
    seen.add(name ?? "");
  }
  assert.equal(total, end, "native result count must equal END");
  assert.ok(total > 0);
  assert.equal(remaining.size, 0, "every fixture is accounted for");
  assert.equal(seen.size, wrapper.functionNames.length);
  assert.ok(textRows >= 33, "large i64/u64 inputs replay through digit text");
  console.log(
    `Excel replay: ${String(count)} f64 rows with equal bits; ${String(textRows)} use large integer text; 0 unbound rows`,
  );
});

await test("integer text inputs and independent output lengths are validated", (): void => {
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
