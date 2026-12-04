import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, symlinkSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const tools = "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc".split(" ");
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");

function run({ missingTool, missingTarget, rustupFails, workflow, missingModule, missingComponent, missingPackage } = {}) {
  const home = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
  try {
    const bin = join(home, "bin");
    mkdirSync(bin);
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    for (const tool of [...tools, "eslint", "prettier"]) {
      if (tool === missingTool) continue;
      let body = "exit 0\n";
      if (tool === "cargo") {
        body = workflow !== undefined || missingComponent || missingPackage
          ? `if [[ "$2" == --version ]]; then [[ "$1" != '${missingComponent ?? ""}' ]]; exit; fi\n`
          : "";
        body += "echo 'unexpected cargo invocation' >&2\nexit 73\n";
      }
      if (tool === "rustup") body = rustupFails ? "exit 9\n" : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(" ")}\n`;
      if (tool === missingModule) body = "exit 8\n";
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}`, { mode: 0o755 });
    }
    const jsTools = join(home, ".local/share/ricemath-js-tools");
    for (const name of ["@types/node", "typescript-eslint"]) {
      if (name !== missingPackage) mkdirSync(join(jsTools, "node_modules", name), { recursive: true });
    }
    let script = join(root, "tools/gate.sh");
    if (workflow !== undefined) {
      mkdirSync(join(home, "tools"));
      mkdirSync(join(home, ".github/workflows"), { recursive: true });
      if (workflow !== null) writeFileSync(join(home, ".github/workflows/ci.yml"), workflow);
      script = join(home, "tools/gate.sh");
      writeFileSync(script, gate.split('step "fixtures match')[0] + "exit 0\n");
    }
    return spawnSync("/bin/bash", [script], {
      env: { HOME: home, PATH: bin, RICEMATH_JS_TOOLS: jsTools },
      encoding: "utf8", timeout: 5000,
    });
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
}

function rejected(options, message) {
  const result = run(options);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of [...tools, "eslint", "prettier"]) {
  test(`Given missing ${tool}, when the gate runs, then it fails before cargo`, () => {
    rejected({ missingTool: tool }, `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate runs, then it fails before cargo`, () => {
    rejected({ missingTarget: target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test("Given failing rustup, when the gate runs, then it reports the list failure", () => {
  rejected({ rustupFails: true }, "cannot list installed Rust targets");
});
for (const [tool, module] of [["perl", "Test2::V0"], ["python3", "pytest"]]) {
  test(`Given missing ${module}, when the gate runs, then it reports the module`, () => {
    rejected({ missingModule: tool }, `required ${tool === "perl" ? "Perl" : "Python"} module ${module} is missing`);
  });
}
for (const [component, name] of [["fmt", "rustfmt"], ["clippy", "clippy"]]) {
  test(`Given missing ${name}, when the gate runs, then it reports the component`, () => {
    rejected({ missingComponent: component }, `required Rust component ${name} is not installed`);
  });
}
for (const name of ["@types/node", "typescript-eslint"]) {
  test(`Given missing ${name}, when the gate runs, then it reports the package`, () => {
    rejected({ missingPackage: name }, `required JavaScript package ${name} is not installed`);
  });
}
test("Given an unpinned action, when the workflow check runs, then it fails", () => {
  const result = run({ workflow: "steps:\n  - uses: actions/checkout@v4\n" });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /workflow action is not pinned by full commit hash/);
});
test("Given a full action hash and tag, when the workflow check runs, then it passes", () => {
  const result = run({ workflow: `steps:\n  - uses: actions/checkout@${"a".repeat(40)} # v4\n` });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
test("Given no workflows, when the workflow check runs, then it passes", () => {
  const result = run({ workflow: null });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
test("Given gate steps, when inspected, then only repository-file guards may skip", () => {
  assert.doesNotMatch(gate, /(?:if|elif|&&|!)\s+have\b|have_go|xll_ready|SKIPPED:.*(?:installed|unavailable)|if.*rustup target list/);
});
