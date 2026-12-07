# demand-c4c962ae notes
Plan: add fresh-point replays for wasm (replay.mjs), Go (expmath_fresh_test.go), Python (test_fresh_points.py) reading tests/sverif/generated/fresh_points.tsv; mark D5.5-D5.12 in docs/sverif/report.md.
First: read tests/sverif.rs to learn column meanings and comparison rule.
- wasm edit done; building wasm and running replay
- go: wrote go/expmath_fresh_test.go; running go test
- python: wrote python/tests/test_fresh_points.py; building capi and running pytest
- report: D5.5/D5.7/D5.10 -> yes; D5.6/8/9/11/12 SKIPPED with reasons; running tools/gate.sh
