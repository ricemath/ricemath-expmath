This attempt addresses the reported refurb FURB109 finding in the Python fresh-point tests.
Read the repository plan and rules, replace the membership list with a tuple, then run focused checks.
The full project gate is reserved for the factory, as required by the session instructions.
Reproduced refurb FURB109 before the edit; replaced the error-case membership list with a tuple. Refurb and the configured Ruff lint/format checks now pass; running the focused binding tests next.
