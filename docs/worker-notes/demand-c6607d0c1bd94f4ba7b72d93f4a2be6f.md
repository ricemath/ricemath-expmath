Plan: fortran/ fpm package; iso_c_binding module over capi, generated once from the header (throwaway script in target/).
Tests: replay tests/fixtures in Fortran + error/C-result tests; gate step; user README; check_pages entry.
Why int64 everywhere for whole numbers: Fortran has no unsigned types, so out-of-range values become a status.
- module + tests + example built; next: run result, README, gate, pages.
- README, page list, gate step, CI setup done; prerequisites test green; next: run full gate.
