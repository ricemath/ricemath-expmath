# demand-6ece45bf notes
Plan: continue wheel task; fix gate failure (a node test failing, likely due to except clauses in python/ files after rename). Run gate, find failing check, fix, commit.
- found: gate-prerequisites.mjs test 46 forbids 'SKIPPED: ...installed'; making setuptools/wheel a required prerequisite instead
