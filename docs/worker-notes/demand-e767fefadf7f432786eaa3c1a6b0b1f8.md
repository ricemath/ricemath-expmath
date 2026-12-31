I will inspect gate preflight checks and called scripts for missing-tool skips.
I will add focused regression coverage before changing missing-tool behavior.
I will preserve optional absent-file steps and standalone package test behavior.
I will run focused checks and language lint; the full gate is reserved for factory validation.
Added regression cases; baseline failed 96 of 123 cases, including absent tools and aggregated diagnostics. Implemented aggregated preflight and fatal language runtime checks; next run focused regression tests.
