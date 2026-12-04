import {
  readFileSync,
  writeFileSync,
  readdirSync,
  mkdirSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  const matrix = type.endsWith("[][]") || type === "Range";
  const base = type.replaceAll("[]", "");
  if (!["number", "boolean", "string", "Cell", "Int", "Range"].includes(base))
    fail(`Unsupported type ${type}`);
  return {
    type: ["Cell", "Int", "Range"].includes(base) ? "any" : base,
    dimensionality: matrix ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export (?:function (\w+)|const (\w+)\s*=)\s*\(([^)]*)\):\s*([\w[\]]+)/gu,
    )) {
      const [, raw, fn, variable, args, result] = match;
      const doc = raw.replace(/^\s*\* ?/gmu, "").trim();
      const id = /@customfunction\s+(\w+)/u.exec(doc)?.[1];
      if (!id) continue;
      const name = fn ?? variable;
      const description = doc.split("@")[0].trim().replace(/\s+/gu, " ");
      if (!description) fail(`${id} (${name}): missing description`);
      const parameters = args
        .split(",")
        .filter((s) => s.trim())
        .map((arg) => {
          const [param, type] = arg.trim().split(/:\s*/u);
          const text = new RegExp(`@param\\s+${param}\\b([^@]*)`, "u").exec(doc)?.[1].trim();
          if (!text) fail(`${id} (${name}): missing @param ${param} text`);
          return { name: param, description: text.replace(/\s+/gu, " "), ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`Duplicate ${id}`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = `${JSON.stringify(data, null, 2)}\n`;
  const path = join(root, "excel/generated/functions.json");
  if (check) {
    const old = existsSync(path) ? readFileSync(path, "utf8") : "";
    if (old !== text) {
      const lines = text.split("\n"),
        before = old.split("\n");
      const line = Array.from({ length: Math.max(lines.length, before.length) }).findIndex(
        (_, i) => lines[i] !== before[i],
      );
      const offset = lines.slice(0, line + 1).join("\n").length;
      const id =
        [...text.slice(0, offset).matchAll(/"id": "([^"]+)"/gu)].at(-1)?.[1] ?? "functions";
      fail(`${id}: functions.json differs at line ${line + 1}`);
    }
  } else {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
}
// Parse the deliberately small XML subset used by this manifest; reject declarations and malformed attributes.
function xml(text) {
  const stack = [],
    nodes = [];
  let roots = 0;
  const clean = text.replace(/<\?xml[^?]*\?>/u, "").replace(/<!--[\s\S]*?-->/gu, "");
  const tokens = clean.match(/<[^>]*>|[^<]+/gu) ?? [];
  if (tokens.join("") !== clean) fail("Malformed XML token");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-f]+);)/iu.test(token)
      )
        fail("Malformed XML text");
      continue;
    }
    if (token.startsWith("</")) {
      if (token !== `</${stack.pop()}>`) fail("Malformed XML closing tag");
      continue;
    }
    const tag = /^<([\w:]+)((?:\s+[\w:]+="[^"<>]*")*)\s*(\/?)>$/u.exec(token);
    if (!tag) fail("Malformed XML tag");
    const attributes = [...tag[2].matchAll(/([\w:]+)="([^"]*)"/gu)];
    if (new Set(attributes.map((m) => m[1])).size !== attributes.length)
      fail("Duplicate XML attribute");
    if (attributes.some((m) => /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-f]+);)/iu.test(m[2])))
      fail("Malformed XML attribute");
    if (!stack.length) roots++;
    const attrs = Object.fromEntries(
      [...tag[2].matchAll(/([\w:]+)="([^"]*)"/gu)].map((m) => [m[1], m[2]]),
    );
    nodes.push({ name: tag[1], attrs });
    if (!tag[3]) stack.push(tag[1]);
  }
  if (stack.length || roots !== 1) fail("Malformed XML document");
  return nodes;
}
function manifest(out) {
  const text = read("excel/manifest.xml"),
    nodes = xml(text);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/iu.test(text))
    fail("Manifest Id must be a GUID");
  const version = JSON.parse(read("excel/package.json")).version;
  if (!text.includes(`<Version>${version}.0</Version>`)) fail("Manifest Version mismatch");
  const namespace = nodes.find(
    (n) => n.name === "bt:String" && n.attrs.id === "Functions.Namespace",
  );
  if (namespace?.attrs.DefaultValue !== "EXPMATH") fail("Manifest namespace must be EXPMATH");
  for (const node of nodes.filter((n) => n.attrs.resid)) {
    if (!nodes.some((n) => n.attrs.id === node.attrs.resid))
      fail(`Missing resource ${node.attrs.resid}`);
  }
  const files = new Set([
    "excel/src/functions.html",
    "excel/src/register.js",
    "excel/generated/functions.json",
  ]);
  const urls = nodes.flatMap((n) =>
    Object.values(n.attrs).filter((v) => v.startsWith("https://localhost:3000/")),
  );
  if (!urls.length) fail("Manifest has no resource URLs");
  for (const node of nodes.filter(
    (n) => n.name === "bt:Url" || (n.name === "SourceLocation" && !n.attrs.resid),
  )) {
    if (!node.attrs.DefaultValue?.startsWith("https://localhost:3000/"))
      fail("Manifest resource URL must use localhost");
  }
  for (const url of urls) {
    const file = new URL(url).pathname.slice(1);
    if (!files.has(file)) fail(`Manifest resource missing: ${file}`);
    const source = file.endsWith("register.js") ? "excel/src/register.ts" : file;
    if (!existsSync(join(root, source)) || (out && !existsSync(join(out, file))))
      fail(`Manifest resource missing: ${file}`);
  }
}
function build(out) {
  if (!out) fail("build requires an output directory");
  out = resolve(out);
  functionsJson(true);
  manifest();
  execFileSync(
    "tsc",
    ["-p", join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", out],
    { stdio: "inherit" },
  );
  const files = [
    "wasm/js/expmath.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ];
  const wasm = "target/wasm/ricemath_expmath_wasm.wasm";
  for (const file of files) {
    const dest = join(out, file);
    mkdirSync(dirname(dest), { recursive: true });
    copyFileSync(join(root, file), dest);
  }
  if (existsSync(join(root, wasm)))
    copyFileSync(join(root, wasm), join(out, "excel/src/ricemath_expmath_wasm.wasm"));
  else console.log("SKIPPED: wasm module has not been built");
  manifest(out);
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest") manifest();
  else if (command === "build") build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
