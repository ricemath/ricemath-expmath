I will fix the author post-check findings in the SVERIF fresh-point generator.
I will preserve the verification scope, generated values, and protected project files.
I will validate the generator, focused Rust tests, and the configured project gate.
Reproduced all 14 reported diagnostics; replaced object callbacks with Callable and reused the oracle mpmath import; simplified iteration and matrix copies.
Pyright, Refurb and Ruff pass; regeneration produced identical TSV data. Active SVERIF tests pass and the ignored F1 witness fails as documented. Full gate is running.
