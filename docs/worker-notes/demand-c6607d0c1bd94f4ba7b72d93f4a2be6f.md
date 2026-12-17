Plan: fortran/ fpm package; iso_c_binding module over capi, generated once from the header (throwaway script in target/).
Tests: replay tests/fixtures in Fortran + error/C-result tests; gate step; user README; check_pages entry.
Why int64 everywhere for whole numbers: Fortran has no unsigned types, so out-of-range values become a status.
- module + tests + example built; next: run result, README, gate, pages.
- README, page list, gate step, CI setup done; prerequisites test green; next: run full gate.
- 2026-12-17T14:18:03Z launcher: no commit for 60 s; 275 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, README.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-c6607d0c1bd94f4ba7b72d93f4a2be6f.md, fortran/.gitignore, fortran/LICENSE-APACHE.
- 2026-12-17T14:19:07Z launcher: no commit for 61 s; 338 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, README.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-c6607d0c1bd94f4ba7b72d93f4a2be6f.md, fortran/.gitignore, fortran/LICENSE-APACHE.
