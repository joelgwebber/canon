---
id: canon-a1be
title: 'Release 0.2.0: first public release, v0.1.0 never went out'
status: shorn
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

#### 2026-12-28T17:02:43Z

*kroq-lead*

Released. Bumped the 12 crates and Cargo.lock to 0.2.0 (nothing else changed in the diff); green bar on the bumped tree: fmt clean, 519 tests pass, clippy shows only the two firewall.rs dead-code warnings that are also on a clean HEAD. Committed d858a95, annotated tag v0.2.0, pushed main and the tag to origin, and created https://github.com/joelgwebber/canon/releases/tag/v0.2.0 with gh release create --notes-from-tag (the tag message is the release body). Findings: there is no GitHub Actions workflow and never was a release (zero runs, zero releases), and v0.1.0 was a local tag that was never pushed, so no binary is built or attached; it is a source release. Reinstalled ~/.cargo/bin/canon from this checkout (canon 0.2.0, signed with the canon dev identity: designated requirement certificate leaf, signature valid) and play-file of the mono asset that failed before now plays through the installed binary.

#### 2026-12-28T17:02:45Z

*kroq-lead · kind: verify · result: pass*

verify: `cargo build -p canon-daemon && ./target/debug/canon --version | grep -q "canon 0.2.0"` -> PASS (exit 0)

#### 2026-12-28T17:02:45Z

*kroq-lead · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn
