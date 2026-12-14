import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const document = await readFile(documentUrl, "utf8");
const exampleUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(text: string, language: string): string {
  const start = text.indexOf(marker);
  assert.notEqual(start, -1, "missing example output marker");
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```", "u").exec(text.slice(start));
  assert.ok(match?.[1], `missing ${language} block after example marker`);
  return match[1];
}
function compareOutput(text: string, actual: string): void {
  const expected = block(text, "text");
  const start = text.indexOf(expected, text.indexOf(marker));
  const firstLine = text.slice(0, start).split("\n").length;
  const before = expected.split("\n");
  const after = actual.split("\n");
  for (let index = 0; index < Math.max(before.length, after.length); index++) {
    assert.equal(after[index], before[index], `docs/excel.md line ${String(firstLine + index)}`);
  }
}

await test("Given the head, when the Excel example runs, then its output equals the guide", async (): Promise<void> => {
  const modulePath = process.env.RICEMATH_EXPMATH_WASM;
  assert.ok(modulePath, "RICEMATH_EXPMATH_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(exampleUrl), modulePath],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
  assert.equal(block(document, "ts"), await readFile(exampleUrl, "utf8"));
});

await test("Given a changed output line, when compared, then the failure names its document line", (): void => {
  const output = block(document, "text");
  const lines = output.trimEnd().split("\n");
  const firstLine = document
    .slice(0, document.indexOf(output, document.indexOf(marker)))
    .split("\n").length;
  for (const [index, line] of lines.entries()) {
    const changed = document.replace(output, output.replace(line, `${line} changed`));
    assert.throws(
      (): void => {
        compareOutput(changed, output);
      },
      new RegExp(`docs/excel\\.md line ${String(firstLine + index)}\\b`, "u"),
    );
  }
});

await test("Given the guide, when read, then every function and required owner section is present", async (): Promise<void> => {
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string; parameters: { name: string }[] }[] };
  for (const fn of metadata.functions) {
    const row = document
      .split("\n")
      .find((line: string): boolean => line.startsWith(`| \`EXPMATH.${fn.id}\` |`));
    assert.ok(row, `missing function table row ${fn.id}`);
    for (const param of fn.parameters)
      assert.ok(row.includes(`\`${param.name}\``), `${fn.id}: ${param.name}`);
  }
  for (const heading of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`## ${heading}\n`), `missing ${heading}`);
  }
  assert.match(document, /Owner steps;.*not run by the gate/u);
  assert.match(document, /nothing (?:is )?published/iu);
  assert.match(document, /XLL/u);
  assert.doesNotMatch(document, /TODO/u);
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  assert.equal(
    readme.split("[Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md)")
      .length - 1,
    1,
  );
});
