I will inspect the repository rules and existing Blood replay workflow.
I will port the eight inverse tangent and cube-root routines from locked libm sources.
I will preserve private APIs and verify exact result bits with focused offline checks.
Blood 0.0.25 is available; CodeGraph has no indexed files. Existing exact replay will be extended.
The initial native signed-zero test fails on missing atan as required. Reading locked operations and preparing translations.
Blood supports .fma (the .mul_add spelling is absent). All eight translations and deterministic oracle inputs are written; fixing syntax and running replay next.
Focused mw-test Blood integration passes (5 tests, 3 seconds). Added native boundary and quadrant coverage and synchronized all distributed NOTICE copies.
Eight focused Rust tests and oracle Clippy pass. Running required generator, notice, scope, documentation and lint checks while native Blood replay completes.
