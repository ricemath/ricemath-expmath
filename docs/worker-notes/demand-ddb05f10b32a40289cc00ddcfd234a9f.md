# Worker notes: EXPMATH-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB

Plan: make wasm/js an installable npm package (@ricemath/expmath), load() with no argument reads
expmath.wasm next to expmath.js (file: URL -> node:fs, else fetch), wasm/build-npm.sh copies the module
and licence files, .github/workflows/npm.yml publishes by OIDC, wasm/tests/package.mjs proves it from an
npm pack tarball. Outside the scope list but required by the task: expmath.d.ts, .gitignore, and
wasm/tests/check-types.mjs (it asserted "private": true).

- surveyed package.json, expmath.js, d.ts, check-types.mjs, gate JS lint (tsc, types: [] so no node types).
