import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/expmath.js";
import { setEngine } from "../src/engine.ts";
import * as custom from "../src/functions.ts";
import { bits, decode, fixtures, results, split } from "./lib/fixtures.ts";

type Input = number | string | (number | string)[][];
const formats = ["nn", "I", "I", "nI", "nI", "nnI", "nnI", "nnnII", "nnnN", "nnNN", "N", "N", "N", "inN", "ninn", "ninN", "un", "u", "iiun", "u", "un", "uin", "uuu", "inn", "inin", "nn", "nn"];
const outputs = ["nnI", "I", "n", "nI", "nI", "nI", "nI", "I", "N", "n", "N", "N", "N", "nI", "I", "I", "inI", "I", "nnI", "I", "I", "nI", "I", "inin", "in", "in", "in"];
function inputs(f: number, slots: string[]): Input[] {
  let cursor = 0;
  const args = [...formats[f] ?? ""].map((kind: string, index: number): Input => {
    if (kind === kind.toLowerCase()) return decode(slots[cursor++] ?? "", kind);
    let count = slots.length - cursor;
    if (f === 7 && index === 3) count -= Number(decode(slots[1] ?? ""));
    if (f === 9 && index === 2) count = Number(decode(slots[1] ?? ""));
    return [Array.from({ length: count }, (): number | string => decode(slots[cursor++] ?? "", kind.toLowerCase()))];
  });
  const [a = 0, b = 0, c = 0, d = 0, e = 0] = args;
  const length = (v: Input): number => Array.isArray(v) ? v.flat().length : 0;
  switch (f) {
    case 1: return [a, length(a), length(a)];
    case 3: case 4: return [b, a];
    case 5: case 6: return [c, a, b];
    case 7: return [d, a, e, c];
    case 8: return [d, a, b, c];
    case 9: return [c, d, a];
    case 10: case 11: case 12: return [a, length(a)];
    case 13: return [c, a, b, length(c)];
    case 14: return [a, b, c, d];
    case 15: return [a, d, b, c, length(d) + 1];
    default: return args;
  }
}
await test("every f64 wrapper member has one custom function and every fixture result replays", async (): Promise<void> => {
  const records = await results();
  const path = process.env.RICEMATH_EXPMATH_WASM;
  assert.ok(path, "RICEMATH_EXPMATH_WASM must name the wasm module");
  const wrapper = await load(await readFile(path));
  setEngine(wrapper);
  for (const member of Object.keys(wrapper.f64).filter((name: string): boolean => name !== "call")) {
    const name = member.replace(/[A-Z]/gu, (letter: string): string => `_${letter.toLowerCase()}`);
    assert.equal(typeof Reflect.get(custom, name), "function", `missing custom function for ${member}`);
  }
  const remaining = await fixtures();
  const seen = new Set<string>();
  let count = 0;
  let total = 0;
  for (const row of records) {
    const [tag, precision = "", number = "", label = "", input = "", output = "", status = ""] = row;
    if (tag === "END 3887") continue;
    if (tag === "S") { assert.ok(remaining.delete(precision), `unknown omission ${precision}`); continue; }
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
    assert.equal(typeof fn, "function", `missing custom function ${name}`);
    const invoke = (): unknown => Reflect.apply(fn as (...args: Input[]) => unknown, undefined, inputs(f, split(input)));
    if (Number(status)) assert.throws(invoke, /#NUM!/u, label);
    else {
      const result = invoke();
      const cells = (Array.isArray(result) ? result.flat() : [result]) as (number | boolean | string)[];
      const kinds = outputs[f] ?? "";
      assert.deepEqual(cells.map((value: number | boolean | string, i: number): string => bits(value, (kinds[i] ?? kinds.at(-1) ?? "n").toLowerCase() === "n" ? "n" : "i")), split(output), label);
    }
    count++;
    seen.add(name ?? "");
  }
  assert.equal(total, 3887);
  assert.equal(remaining.size, 0, "every fixture is accounted for");
  assert.equal(seen.size, wrapper.functionNames.length);
  console.log(`Excel replay: ${count} f64 rows with equal bits; 0 unbound rows`);
});
