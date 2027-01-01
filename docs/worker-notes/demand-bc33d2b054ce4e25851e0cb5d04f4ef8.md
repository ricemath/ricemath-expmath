Fix the reported FURB113 finding in tools/blood_reference.py without changing generated Rust source.
Inspect repository instructions and run focused validation of the reference generator.
Do not run the whole project gate or change unrelated kernels.
Replaced consecutive append calls with extend; refurb, Ruff, focused Blood policy tests (5/5), changed-folder lint and diff whitespace checks passed.
The supplied base predates tools/blood_reference.py; compared the pre-edit append implementation with the fixed implementation instead. Generated Rust is byte-identical.
Full gate, all-language lint, Blood compiler replay and workspace suite were not run: this attempt uses focused checks for the reported Python style fix; whole-gate commands are prohibited.
Finished: FURB113 is resolved without changing generated reference behavior.
