// Given/When/Then integration checks use Node because this project has no pytest suite.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  cpSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "..");
const checker = join(root, "tools/blood_gate.py");
function run(args, cwd = root) {
  return spawnSync("python3", ["-I", checker, ...args], {
    cwd,
    encoding: "utf8",
    timeout: 10000,
  });
}

test("Given clean sources, when policy runs, then it accepts comments and rejects isolated violations", (t) => {
  const work = mkdtempSync(join(tmpdir(), "blood-policy-"));
  t.after(() => rmSync(work, { recursive: true, force: true }));
  cpSync(join(root, "blood"), join(work, "blood"), { recursive: true });
  cpSync(join(root, "Cargo.toml"), join(work, "Cargo.toml"));
  assert.equal(run(["policy"], work).status, 0);
  const trials = [
    ["workspace.blood", (s) => s.replace("0.0.25", "0.0.24")],
    ["expmath/package.blood", (s) => s.replace("0.1.2", "0.1.1")],
    ["expmath/package.blood", (s) => s.replace("caps: []", "caps: [.Fs]")],
    [
      "expmath/package.blood",
      (s) => s.replace("caps: []", "caps: [], deps: []"),
    ],
    [
      "expmath/package.blood",
      (s) => s.replace("caps: []", "caps: [], test_deps: []"),
    ],
    [
      "check/package.blood",
      (s) => s.replace("Package {", "Package { ffi: [],"),
    ],
    ["expmath/error.blood", (s) => `${s}\nextern fn foreign()\n`],
    ["expmath/error.blood", (s) => `${s}\nextern service Foreign {}\n`],
    ["expmath/error.blood", (s) => `${s}\nextern {}\n`],
    [
      "expmath/error.blood",
      (s) => `${s}\nfn bad() { std.sys.Fs.read_text("x") }\n`,
    ],
    ...[
      "exp",
      "exp2",
      "expm1",
      "ln",
      "log1p",
      "log2",
      "log10",
      "pow",
      "sin",
      "cos",
      "sin_cos",
      "tan",
      "asin",
      "acos",
      "atan",
      "atan2",
      "sinh",
      "cosh",
      "tanh",
      "cbrt",
      "hypot",
      "erf",
      "erfc",
    ].map((name) => [
      "expmath/error.blood",
      (s) => `${s}\nfn bad() { std.f64.${name} (1.0) }\n`,
    ]),
  ];
  for (const [name, change] of trials) {
    const path = join(work, "blood", name);
    const original = readFileSync(path, "utf8");
    writeFileSync(path, change(original));
    const result = run(["policy"], work);
    assert.notEqual(result.status, 0, name);
    assert.match(
      result.stdout + result.stderr,
      new RegExp(name.replaceAll(".", "\\.")),
    );
    writeFileSync(path, original);
  }
  for (const suffix of ["c", "h", "rs", "a", "so", "dll", "rlib"]) {
    // Each artifact gets its own tree so no earlier violation can mask this one.
    const foreign = mkdtempSync(join(tmpdir(), "blood-linkage-"));
    t.after(() => rmSync(foreign, { recursive: true, force: true }));
    cpSync(join(root, "blood"), join(foreign, "blood"), { recursive: true });
    cpSync(join(root, "Cargo.toml"), join(foreign, "Cargo.toml"));
    writeFileSync(join(foreign, "blood", `foreign.${suffix}`), "forbidden");
    const result = run(["policy"], foreign);
    assert.notEqual(result.status, 0, suffix);
    assert.match(result.stdout + result.stderr, /C or Rust.*forbidden/);
  }
  const path = join(work, "blood/expmath/error.blood");
  writeFileSync(
    path,
    `${readFileSync(path, "utf8")}\n// extern std.sys.Fs\n/* extern /* nested */ std.sys.Fs */\n`,
  );
  assert.equal(run(["policy"], work).status, 0);
});

test("Given current test output, when checked, then cached, partial and empty runs fail", () => {
  const count = readdirSync(join(root, "blood"), { recursive: true })
    .filter((p) => p.endsWith(".blood") && !p.split("/").includes(".blood"))
    .reduce(
      (n, p) =>
        n +
        (
          readFileSync(join(root, "blood", p), "utf8").match(
            /^\s*test\s+"/gm,
          ) || []
        ).length,
      0,
    );
  const good = `picked=${count} executed=${count} passed=${count} failed=0 skipped=0 refused=0`;
  assert.equal(run(["tests", good]).status, 0);
  for (const bad of [
    good.replace(`executed=${count}`, "executed=0"),
    good.replace(`passed=${count}`, `passed=${count - 1}`),
    good.replace("skipped=0", "skipped=1"),
    "",
    `${good}\n${good}`,
  ]) {
    assert.notEqual(run(["tests", bad]).status, 0);
  }
});

test("Given joined integration, when inspected, then Blood follows languages and precedes final pages", () => {
  const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
  assert.equal((gate.match(/^step "Blood/gm) || []).length, 1);
  assert.ok(gate.indexOf('step "Blood') > gate.indexOf('step "Visual Basic'));
  assert.ok(gate.indexOf('step "user pages:') > gate.indexOf('step "Blood'));
  const step = readFileSync(join(root, "tools/gate.d/50-blood.sh"), "utf8");
  assert.match(step, /require_tool blood/);
  assert.match(step, /blood_gate.py tests/);
  assert.match(step, /node --test tests\/blood_gate.mjs/);
  const ignore = readFileSync(join(root, ".gitignore"), "utf8");
  assert.ok(
    ignore.includes("blood/.blood/") && ignore.includes("blood/*/.blood/"),
  );
});

test("Given PATH without blood, when the step starts, then it fails naming blood", (t) => {
  const empty = mkdtempSync(join(tmpdir(), "blood-path-"));
  t.after(() => rmSync(empty, { recursive: true, force: true }));
  const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
  const helper = gate.match(/^require_tool\(\) \{[\s\S]*?^\}/m)[0];
  const result = spawnSync(
    "/bin/bash",
    ["-c", `${helper}\n. ./tools/gate.d/50-blood.sh`],
    {
      cwd: root,
      env: { PATH: empty },
      encoding: "utf8",
      timeout: 1000,
    },
  );
  assert.notEqual(result.status, 0);
  assert.match(result.stdout + result.stderr, /MISSING TOOL: blood/);
  assert.doesNotMatch(result.stdout + result.stderr, /skipped|passed|Compared/);
});

test("Given Blood sources and page paths, when scope resolves them, then Blood is selected", () => {
  const result = spawnSync(
    "python3",
    [
      "-I",
      "-c",
      `
import importlib.util
spec = importlib.util.spec_from_file_location("scope", "tools/gate_scope.py")
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
assert m.owner("blood/expmath/error.blood") == "blood"
assert m.owner("docs/blood.md") == "blood"
assert m.language("Blood: offline replay") == "blood"
assert m.kept(["blood/check/check.blood"]) == {"blood"}
print("Blood scope: ok")
`,
    ],
    { cwd: root, encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
