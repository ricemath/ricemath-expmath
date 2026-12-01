# EXPMATH-PSLQ-INTEGER-RELATIONS

Implement `pslq` in `src/pslq.rs` from the module doc (operation order is part of the fixture decisions): input checks, zero-entry unit vector, then normalize, H, reduce, swap, corner rotation, partial reduce, relation test and norm bound. Fixed stack arrays only. Prove it with `tests/pslq.rs` replay (41/8 f64, 29/8 f32) and route P, then set `spec/pslq.yaml` to implemented and run `tools/gate.sh`.

- Read the stub, spec, error/float helpers, replay helper and the float model in `tools/oracle/formulas.py` (same order as the stub). Next: write tests and `pslq`.
