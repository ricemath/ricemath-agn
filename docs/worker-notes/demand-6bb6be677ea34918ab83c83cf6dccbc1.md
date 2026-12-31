Read repository rules and inventory the plain API before changing behavior.
Capture baseline pins, then add edge sweeps and fixed-seed laws.
Fix exposed invalid-result faults within the permitted paths and preserve ordinary results.
Run focused tests; the merge service owns the whole gate.
- 2026-12-31T08:32:14Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-6bb6be677ea34918ab83c83cf6dccbc1.md.
Inventoried signatures and wrote 156 baseline calls plus 104 scalar edge sweeps; capturing pins before changing source behavior.
- 2026-12-31T08:34:16Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-6bb6be677ea34918ab83c83cf6dccbc1.md, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs, tools/oracle/plain_api.py.
Captured 156 pins before source changes. Version test failed as intended; all 104 scalar sweeps passed. Added slice/integer sweeps, name audit and seeded laws. mw-test needs --full to avoid its unsupported Cargo collect-only path.
Slice sweep reproduced Ok(NaN) in profile velocities. Added finite-result checks in Rust/Go/Ada, matching regression cases, ARM64 gate step, and supplementary metadata validation gaps. Running focused tests and lint.
- 2026-12-31T08:40:20Z launcher: no commit for 60 s; 577 s elapsed. Files changed so far: CHANGELOG.d/libm-edge-pins.md, Cargo.toml, ada/src/ricemath_agn-outflow.adb, ada/tests/test_replay_lf_outflow.adb, docs/expansion/libm-edge-pins-rs.md, docs/validation-gaps.tsv, docs/worker-notes/demand-6bb6be677ea34918ab83c83cf6dccbc1.md, go/edge_profiles_test.go, go/outflow_profile.go, src/outflow.rs, tests/api_names.rs, tests/data/plain_api.tsv.
Native edge tests pass (9 tests, 0.31 s); pins and name audit pass. Seeded laws pass (7 tests, 0.87 s). Ada replay passes 109 checks; focused Go profile tests pass. Running ARM64 and affected replay checks.
ARM64 pins, names, edges and laws pass. Tightened the result guard to reject NaN only, preserving previous infinity-only outcomes as required by the behavior-change restriction. Added an explicit Rust error regression for both collapsed profiles.
Final review: all 163 pins and 22 new tests pass on native/ARM64; affected numeric replay tests and C boundary calls pass. Strict relative law tolerances retain the published validation limits. Whole gate remains assigned to merge checks.
Stopped after final verification: strict relative property laws pass again on ARM64; generated reports, parts, lint baseline, exact-number checks and whitespace checks are current. No push, publish or whole-gate run; gate criterion awaits merge tests.
