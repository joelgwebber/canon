---
id: canon-844a
title: canon player ignores the server's per-output mode; DLNA shows no track length
status: shaving
type: bug
priority: 2
created: '2026-12-18T03:16:51Z'
tags:
- dlna
---

Joel switched the Samsung QN95BA to `standard` in the TUI, and the art still didn't change at natural track ends.

Cause: `canon player` executes playback with built-in default settings (`Defaults` in `crates/canon-daemon/src/player.rs`), and the default output mode is `flow`. The server's per-output settings never reach it. The comment there says "flow mode off", which went stale when `flow` became the default.

Also: the DIDL canon hands a DLNA renderer has no `duration`, so the TV always shows a length of 0:00. In `standard` mode the stream has a length (the track minus where it starts), so we can give it.

#### 2026-12-18T03:16:55Z

*dlna-7de0 · kind: move · from: hairy · to: shaving · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
