This attempt addresses the reported refurb FURB109 finding in the Python fresh-point tests.
Read the repository plan and rules, replace the membership list with a tuple, then run focused checks.
The full project gate is reserved for the factory, as required by the session instructions.
Reproduced refurb FURB109 before the edit; replaced the error-case membership list with a tuple. Refurb and the configured Ruff lint/format checks now pass; running the focused binding tests next.
The mw-test wrapper selected Cargo for the Python file and collected zero tests, so it could not validate this change. Used the project's declared focused pytest command against the existing native library instead.
Finished: focused Python fresh-point tests passed (4 passed in 0.10s); refurb and configured Ruff lint/format checks passed. The full gate and unrelated language lint steps remain for the factory; no numerical behavior or test assertions changed.
