---
id: canon-a1be
title: 'Release 0.2.0: first public release, v0.1.0 never went out'
status: shaving
type: task
priority: 2
created: '2026-12-28T16:59:50Z'
verify: cargo build -p canon-daemon && ./target/debug/canon --version | grep -q "canon 0.2.0"
---

#### 2026-12-28T16:59:54Z

*kroq-lead · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-28T17:01:20Z

*kroq-lead · kind: verify · result: pass*

verify: `cargo build -p canon-daemon && ./target/debug/canon --version | grep -q "canon 0.2.0"` -> PASS (exit 0)
