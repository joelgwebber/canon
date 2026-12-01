---
id: canon-b3a5
title: 'Connections: per-login capabilities for every service'
status: shorn
type: feature
priority: 2
created: '2026-09-24T21:27:55Z'
updated: '2026-09-26T21:23:15Z'
tags:
- arch
verify: cargo test --workspace
---

Build the design in docs/connections.md (agreed 2026-09-24, from [canon-699d](/canon/yaks/69/canon-699d.md)): connections named by (service, method) with declared and verified capabilities, connectors that describe their login methods as data, routing by capability, typed NotEntitled errors. One account per service per instance.

#### 2026-09-26T21:23:12Z

*Joel Webber*

Done: docs/connections.md steps 1-5 built ([canon-c739](/canon/yaks/c7/canon-c739.md) connections/Tidal, [canon-8565](/canon/yaks/85/canon-8565.md) probing, [canon-8b07](/canon/yaks/8b/canon-8b07.md) + [canon-6272](/canon/yaks/62/canon-6272.md) Spotify Web API, [canon-52fb](/canon/yaks/52/canon-52fb.md) + [canon-c6ac](/canon/yaks/c6/canon-c6ac.md) Spotify audio), with ISRC matching ([canon-b391](/canon/yaks/b3/canon-b391.md), [canon-4054](/canon/yaks/40/canon-4054.md)) under [canon-880e](/canon/yaks/88/canon-880e.md). Later options stay in the doc: official Tidal v2 for library access, canon as a Spotify Connect receiver.

#### 2026-09-26T21:23:15Z

*Joel Webber*

verify: `cargo test --workspace` -> PASS (exit 0)