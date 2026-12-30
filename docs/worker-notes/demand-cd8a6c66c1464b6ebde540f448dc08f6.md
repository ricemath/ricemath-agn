Plan: read AGENTS.md, java/README + csharp pattern, write tools/gen_swift.py, swift package, gate.sh, page. Commit often.
t1: read header/java pattern; writing tools/gen_swift.py (scalar wrappers, enums, structs), then Package, gate.sh, tests, page
- 2026-12-30T22:45:53Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-cd8a6c66c1464b6ebde540f448dc08f6.md.
t2: generator + Package + Support/Settings swift written; next build
t3: package builds, example runs; next tests, gate.sh, tsv, page
t4: tests written; next tsv, build+run tests
- 2026-12-30T22:51:00Z launcher: no commit for 60 s; 428 s elapsed. Files changed so far: .gitignore, docs/worker-notes/demand-cd8a6c66c1464b6ebde540f448dc08f6.md, swift/Package.swift, swift/Sources/CRiceMathAgn/module.modulemap, swift/Sources/RiceMathAgn/Enums.g.swift, swift/Sources/RiceMathAgn/Functions.g.swift, swift/Sources/RiceMathAgn/Replay.g.swift, swift/Sources/RiceMathAgn/Settings.swift, swift/Sources/RiceMathAgn/Support.swift, swift/Sources/RiceMathAgnExample/main.swift, swift/not-in-this-package.tsv, swift/tests/RiceMathAgnTests/BehaviourTests.swift.
t5: tests pass (except coverage fixed), gate.sh, page, check_page.py written; fixing ruff findings in gen_swift.py, then run gate pieces and commit
t6: swift/gate.sh green, skip path ok, CHANGELOG line; done
