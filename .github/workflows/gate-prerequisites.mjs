import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, symlinkSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const tools = "aarch64-linux-gnu-gcc qemu-aarch64 c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc gfortran fpm cobc gprbuild gprls gnatformat gnatcheck gnatprove javac java javadoc jar dotnet pyright maturin kotlinc php swift swiftc pkg-config git bash sh dirname awk sed grep sort find cmp diff cp mkdir mktemp tar env nice readlink basename head tail cut touch uname cat rm mv rmdir".split(" ");
const targets = ["aarch64-unknown-linux-gnu", "thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");

function run({ missingTool, missingTools = [], missingTarget, rustupFails, workflow, missingModule, missingComponent, missingPackage, missingImport, gnatcheckInOwnFolder = false, inline = false } = {}) {
  const home = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
  try {
    const bin = join(home, "bin");
    mkdirSync(bin);
    for (const tool of [...tools, "eslint", "prettier"]) {
      if (tool === missingTool || missingTools.includes(tool)) continue;
      let body = "exit 0\n";
      if (tool === "cargo") {
        body = `if [[ "$2" == --version ]]; then [[ "$1" != '${missingComponent ?? ""}' ]]; exit; fi\n`;
        body += "echo 'unexpected cargo invocation' >&2\nexit 73\n";
      }
      if (tool === "rustup") body = rustupFails ? "exit 9\n" : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(" ")}\n`;
      if (tool === missingModule) body = "exit 8\n";
      if (missingImport && tool === missingImport[0]) body = `[[ "$*" != *'${missingImport[1]}'* ]]\n`;
      if (tool === "gprls" && !missingImport) body = "[[ \"$*\" == '-P aunit -s' ]]\n";
      if (tool === "python3" && !missingModule && !missingImport) body = "[[ \"$*\" != *maturin* && \"$*\" != *'import build'* ]]\n";
      if (tool === "gnatcheck" && gnatcheckInOwnFolder) {
        const own = join(home, ".local/opt/gnatcheck/gate-bin");
        mkdirSync(own, { recursive: true });
        writeFileSync(join(own, tool), `#!/bin/bash\n${body}`, { mode: 0o755 });
        continue;
      }
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}`, { mode: 0o755 });
    }
    const jsTools = join(home, ".local/share/ricemath-js-tools");
    for (const name of ["@types/node", "typescript-eslint"]) {
      if (name !== missingPackage) mkdirSync(join(jsTools, "node_modules", name), { recursive: true });
    }
    mkdirSync(join(home, "tools"));
    mkdirSync(join(home, ".github/workflows"), { recursive: true });
    if (workflow != null) writeFileSync(join(home, ".github/workflows/ci.yml"), workflow);
    const script = join(home, "tools/gate.sh");
    const preflight = gate.split('python3 -I tools/parts.py --write')[0];
    const workflowStep = gate.slice(gate.indexOf('step "workflow actions are pinned'), gate.indexOf('step "workflow action pins:'));
    writeFileSync(script, preflight + (workflow !== undefined ? workflowStep : "") + "exit 0\n");
    return spawnSync("/bin/bash", inline ? ["-c", readFileSync(script, "utf8"), script] : [script], {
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
  assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of [...tools, "eslint", "prettier"]) {
  test(`Given missing ${tool}, when the gate runs, then it fails before cargo`, () => {
    rejected({ missingTool: tool }, tool);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate runs, then it fails before cargo`, () => {
    rejected({ missingTarget: target }, target);
  });
}
test("Given failing rustup, when the gate runs, then it reports the list failure", () => {
  rejected({ rustupFails: true }, "rustup target list --installed");
});
for (const [tool, module] of [["perl", "Test2::V0"], ["python3", "pytest"]]) {
  test(`Given missing ${module}, when the gate runs, then it reports the module`, () => {
    rejected({ missingModule: tool }, module);
  });
}
test("Given missing testthat, when the gate runs, then it reports the R package", () => {
  rejected({ missingModule: "Rscript" }, "testthat");
});
for (const [component, name] of [["fmt", "rustfmt"], ["clippy", "clippy"]]) {
  test(`Given missing ${name}, when the gate runs, then it reports the component`, () => {
    rejected({ missingComponent: component }, name);
  });
}
for (const name of ["@types/node", "typescript-eslint"]) {
  test(`Given missing ${name}, when the gate runs, then it reports the package`, () => {
    rejected({ missingPackage: name }, name);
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
  assert.doesNotMatch(gate, /SKIPPED:/);
  for (const language of ["kotlin", "php", "swift", "vb"]) {
    assert.doesNotMatch(readFileSync(join(root, language, "gate.sh"), "utf8"), /SKIPPED:/);
  }
  assert.doesNotMatch(gate, /(?:if|elif|&&|!)\s+have\b|have_go|xll_ready|SKIPPED:.*(?:installed|unavailable)/);
});

function checkRelease(citation, zenodo) {
  const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
  assert.ok(start >= 0, "release validation step must exist");
  const end = gate.indexOf('\nstep ', start + 1);
  const home = mkdtempSync(join(tmpdir(), "gate-release-"));
  try {
    writeFileSync(join(home, "CITATION.cff"), citation);
    writeFileSync(join(home, ".zenodo.json"), zenodo);
    return spawnSync("/bin/bash", ["-euc", 'step() { :; }\n' + gate.slice(start, end)], {
      cwd: home, encoding: "utf8", timeout: 5000,
      env: { PATH: process.env.PATH },
      input: "",
    });
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
}

const citation = readFileSync(join(root, "CITATION.cff"), "utf8");
function zenodoText() {
  return readFileSync(join(root, ".zenodo.json"), "utf8");
}

test("Given real release files, when the release step runs, then it passes with blank owner fields", () => {
  const result = checkRelease(citation, zenodoText());
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const file of ["CITATION.cff", ".zenodo.json"]) {
  test(`Given a filled doi in ${file}, when the release step runs, then it fails`, () => {
    const data = JSON.parse(zenodoText());
    if (file === ".zenodo.json") data.doi = "filled";
    const result = checkRelease(file === "CITATION.cff" ? citation + '\ndoi: "filled"\n' : citation, JSON.stringify(data));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /doi must be empty/);
  });
}

test("Given the CI gate job, when inspected, then it runs in the shared image by digest with a full checkout", () => {
  const workflow = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}\n/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c$/m);
  assert.match(workflow, /^        with:\n          fetch-depth: 0$/m);
  assert.match(workflow, /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
  for (const line of workflow.split("\n").filter((line) => line.includes("uses:"))) {
    assert.match(line, /uses: [\w/-]+@[a-f0-9]{40} # v\S+$/);
  }
  for (const text of ["rustup", "setup-node", "setup-go", "dtolnay", "apt-get", "perltidy"]) {
    assert.ok(!workflow.includes(text), `the gate job installs nothing: ${text}`);
  }
  const commands = [
    "git config --global --add safe.directory",
    "bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs",
    "nice -n 10 tools/gate.sh",
  ];
  let previous = -1;
  for (const command of commands) {
    const position = workflow.indexOf(command);
    assert.ok(position > previous, `missing or out-of-order command: ${command}`);
    previous = position;
  }
});

test('Given explicitly empty CFF owner fields, when the release step runs, then it passes', () => {
  const result = checkRelease(citation + '\norcid: ""\ndoi: ""\ndate-released: ""\n', zenodoText());
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const key of ["orcid", "date-released"]) {
  test(`Given a filled CFF ${key}, when the release step runs, then it fails`, () => {
    const result = checkRelease(citation + `\n  ${key}: "filled"\n`, zenodoText());
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(`${key} must be empty`), result.stderr);
  });
}
for (const [name, mutate, message] of [
  ["mismatched title", (data) => { data.title = "different"; }, "title must match"],
  ["wrong license", (data) => { data.license = "different"; }, "license must be"],
  ["filled publication date", (data) => { data.publication_date = "filled"; }, "publication_date must be empty"],
  ["filled creator ORCID", (data) => { data.creators.push({ name: "Rice, Kevin J.", orcid: "filled" }); }, "creator orcid must be empty"],
  ["missing DOI", (data) => { delete data.doi; }, "doi must be empty"],
  ["missing creators", (data) => { delete data.creators; }, "creators must be a nonempty list"],
]) {
  test(`Given ${name} in Zenodo metadata, when the release step runs, then it fails`, () => {
    const data = JSON.parse(zenodoText());
    mutate(data);
    const result = checkRelease(citation, JSON.stringify(data));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(message), result.stderr);
  });
}
for (const key of ["cff-version", "title", "license"]) {
  test(`Given missing CFF ${key}, when the release step runs, then it fails`, () => {
    const changed = citation.split("\n").filter((line) => !line.startsWith(`${key}:`)).join("\n");
    const result = checkRelease(changed, zenodoText());
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(key), result.stderr);
  });
}
test("Given malformed JSON, when the release step runs, then it fails", () => {
  const result = checkRelease(citation, "{");
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /release files:/);
});

function checkPackage(list, exitCode = 0) {
  const start = gate.indexOf('step "crates.io package: file list and size"');
  assert.ok(start >= 0, "crates.io package step must exist");
  const end = gate.indexOf("\nstep ", start + 1);
  const home = mkdtempSync(join(tmpdir(), "gate-package-"));
  try {
    writeFileSync(join(home, "list.txt"), list.join("\n") + "\n");
    writeFileSync(join(home, "cargo"), `#!/bin/sh\ncat '${join(home, "list.txt")}'\nexit ${exitCode}\n`, { mode: 0o755 });
    return spawnSync("/bin/bash", ["-euc", "step() { :; }\n" + gate.slice(start, end)], {
      cwd: root, encoding: "utf8", timeout: 30000,
      env: { PATH: `${home}:${process.env.PATH}` },
      input: "",
    });
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
}

function packageList() {
  const manifest = readFileSync(join(root, "Cargo.toml"), "utf8");
  const block = manifest.match(/^include = \[([\s\S]*?)^\]/m);
  assert.ok(block, "Cargo.toml must have an include list");
  const patterns = [...block[1].matchAll(/"\/([^"]+)"/g)].map((match) => match[1]);
  const files = spawnSync("git", ["-C", root, "ls-files"], { encoding: "utf8" }).stdout.split("\n");
  return files.filter((file) => patterns.some((pattern) =>
    pattern.endsWith("/**") ? file.startsWith(pattern.slice(0, -2)) : file === pattern));
}

test("Given the package list of this repository, when the crates.io step runs, then it passes", () => {
  const list = packageList();
  assert.ok(list.includes("src/lib.rs") && list.includes("LICENSE-MIT"), list.join(" "));
  const result = checkPackage([...list, "Cargo.toml.orig", ".cargo_vcs_info.json"]);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test("Given a path outside the allowed list, when the crates.io step runs, then it fails and names it", () => {
  const result = checkPackage([...packageList(), "docs/release-checklist-0.1.md"]);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /not allowed in the package: docs\/release-checklist-0\.1\.md/);
});
test("Given a list without LICENSE-MIT, when the crates.io step runs, then it fails", () => {
  const result = checkPackage(packageList().filter((file) => file !== "LICENSE-MIT"));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required file not in the package: LICENSE-MIT/);
});
test("Given a failing cargo, when the crates.io step runs, then it fails", () => {
  const result = checkPackage(packageList(), 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  assert.match(workflow, /^permissions:\n  contents: read\n/m);
  assert.match(workflow, /crates-io-auth-action@[a-f0-9]{40} # v\S+/);
  assert.equal(workflow.match(/secrets\./g), null);
  for (const line of workflow.split("\n").filter((line) => line.includes("uses:"))) {
    assert.match(line, /uses: [\w/-]+@[a-f0-9]{40} # \S+$/);
  }
  const [check, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish, "job publish-crate must exist");
  assert.match(check, /^  check:$/m);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^      id-token: write$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup/);
  assert.doesNotMatch(check, /id-token/);
  for (const text of ["cargo test --workspace --locked --release",
    'test "${GITHUB_REF_NAME}" = "v${v}"', "cargo package --locked"]) {
    assert.ok(check.includes(text), text);
  }
  const step = "      - run: cargo publish --locked\n        if: steps.exists.outputs.found == 'false'\n" +
    "        env:\n          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}\n";
  assert.ok(publish.includes(step), "the cargo publish step must take the short-lived token");
  assert.equal(workflow.match(/secrets\./g), null);
  assert.equal(publish.match(/steps\.auth\.outputs\.token/g)?.length, 1);
  assert.equal(publish.match(/if: steps\.exists\.outputs\.found == 'false'/g)?.length, 3);
}

test("Given the release workflow, when inspected, then it publishes only from a tag with a short-lived token", () => {
  const workflow = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
  checkReleaseWorkflow(workflow);
  const check = workflow.split(/^  publish-crate:$/m)[0];
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  const checkout = "uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1";
  assert.ok(ci.includes(checkout), "ci.yml pins the same checkout action");
  assert.ok(check.includes(checkout), "the check job pins the same checkout action");
});

test("Given the token at job level or in a second step, when the release workflow is checked, then it fails", () => {
  const workflow = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
  const token = "secrets.CARGO_REGISTRY_TOKEN";
  const job = workflow.replace("    environment: crates-io\n",
    "    environment: crates-io\n    env:\n      T: ${{ " + token + " }}\n");
  assert.throws(() => checkReleaseWorkflow(job));
  const second = workflow.replace("      - run: cargo publish --locked\n",
    "      - run: echo hi\n        env:\n          T: ${{ " + token + " }}\n      - run: cargo publish --locked\n");
  assert.throws(() => checkReleaseWorkflow(second));
});

test("Given id-token in the check job, when the release workflow is checked, then it fails", () => {
  const workflow = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
  const moved = workflow.replace("    runs-on: ubuntu-24.04\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n      - uses: dtolnay/rust-toolchain@e97e2d8cc328f1b50210efc529dca0028893a2d9 # stable\n        with:\n          toolchain: ${{ env.LIB_TOOLCHAIN }}\n          components: clippy, rustfmt\n      - run: cargo fetch --locked",
    "    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n      - uses: dtolnay/rust-toolchain@e97e2d8cc328f1b50210efc529dca0028893a2d9 # stable\n        with:\n          toolchain: ${{ env.LIB_TOOLCHAIN }}\n          components: clippy, rustfmt\n      - run: cargo fetch --locked");
  assert.notEqual(moved, workflow, "the mutation must change the check job");
  assert.throws(() => checkReleaseWorkflow(moved));
});

test("Given gate-setup.sh, when inspected, then it installs no tool and only fetches crates", () => {
  const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8")
    .split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
  for (const pattern of [/\bapt(-get)?\b|\bsudo\b|\bcpanm\b|\bnpm\s+install\b|\bpip3?\b|\bgo\s+install\b|\brustup\b|\bcargo\s+install\b|\binstall\s+-y\b/]) {
    assert.doesNotMatch(setup, pattern);
  }
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});

test("Given several absent programs, when preflight runs, then it names every missing program", () => {
  const result = run({ missingTools: ["maturin", "gnatprove", "swift"] });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  for (const name of ["maturin", "gnatprove", "swift"]) assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation|GATE GREEN/);
});

test("Given all prerequisites, when preflight runs, then it succeeds without importing maturin or build", () => {
  const result = run();
  assert.equal(result.status, 0, result.stdout + result.stderr);
  const preflight = gate.split('python3 -I tools/parts.py --write')[0];
  assert.doesNotMatch(preflight, /import (?:maturin|build)\b/);
});

for (const [program, token, name] of [
  ["python3", "import setuptools", "setuptools"],
  ["python3", "import wheel", "wheel"],
  ["python3", "import pip", "pip"],
  ["python3", "import venv", "venv"],
  ["Rscript", "codetools", "codetools"],
  ["gprls", "-P aunit", "AUnit"],
  ["php", "extension_loaded", "PHP ffi"],
]) {
  test(`Given absent ${name}, when preflight runs, then it fails and names it`, () => {
    rejected({ missingImport: [program, token] }, name);
  });
}

test("Given gnatcheck in its own installation folder, when preflight runs, then it finds it", () => {
  const result = run({ gnatcheckInOwnFolder: true });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [language, tool] of [["kotlin", "kotlinc"], ["php", "php"], ["swift", "swift"], ["vb", "dotnet"]]) {
  test(`Given absent ${tool}, when the ${language} script runs alone, then it fails before building`, () => {
    const home = mkdtempSync(join(tmpdir(), "language-missing-tool-"));
    try {
      symlinkSync("/usr/bin/dirname", join(home, "dirname"));
      const result = spawnSync("/bin/bash", [join(root, language, "gate.sh")], {
        env: { HOME: home, PATH: home }, encoding: "utf8", timeout: 1000,
      });
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
      assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|cargo/);
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  });
}

test("Given preflight passed through bash -c by a scoped review, when it runs, then it resolves the repository", () => {
  const result = run({ inline: true });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
