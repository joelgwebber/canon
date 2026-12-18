---
id: canon-a778
title: Seeking on the Samsung TV loses the connection ("unsupported format")
status: shaving
type: bug
priority: 2
created: '2026-12-18T02:10:13Z'
tags:
- dlna
---

Split from [canon-7de0](/canon/yaks/7d/canon-7de0.md). On the Samsung QN95BA 55 (DLNA, `192.168.0.117:9197`), seeking within a track often loses the session, and the TV shows "unsupported format".

A DLNA seek hands the TV a new stream that starts at the seek point. The TV's complaint points at that stream's start: check what the first bytes look like (FLAC header/STREAMINFO, the replayed header + live edge in `stream_server`) and how it differs from a track's start. Also check what the TV probes first: it opens and drops two connections before the real fetch.

#### 2026-12-18T02:20:49Z

*dlna-7de0 · kind: move · from: hairy · to: shaving · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
