Restore exact signed dyadic continued-fraction round trips within the authorized file set.
Read the plan, provenance, implementation and regression tests before changing the arithmetic.
Enable the regression first, preserve integer expansion and allocation-free numerical bounds.
Run focused Rust tests, then the configured project gate and record its result.
Enabled dyadic_round_trips and reproduced the two-ULP failure at -477/1024; add checked i128 reconstruction for exactly representable dyadics, preserving the existing float fallback.
Checked i128 dyadic reconstruction passes the enabled regression and new signed f32/f64 range tests; fixture replay and overflow fallback pass, and clippy is clean. Run the complete gate next.
First gate stopped at rustfmt on two test assertions; formatted the authorized test file and restarted the gate without changing arithmetic or fixtures.
