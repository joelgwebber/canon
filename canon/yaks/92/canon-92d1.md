---
id: canon-92d1
title: 'canon fetch: save a track''s original stream to a file'
status: shaving
type: task
priority: 3
created: '2026-12-24T20:31:38Z'
tags:
- cli
---

For the KROQ mixtape (kroq farm, yak-bf78): songs need to exist as local files so an offline build can trim, crossfade and level them.

`canon fetch <tidal|spotify> <id> --out <path>` opens the track through the same `Source` path playback uses, reads the stream from the start to its end, and writes those bytes unchanged. The extension is chosen from the bytes (`fLaC` → `.flac`, `ftyp` → `.m4a`, `OggS` → `.ogg`), so a Tidal DASH stream (fMP4) isn't mislabelled as bare FLAC. It prints one JSON line: path, codec, sample rate, bit depth, served quality, and for Tidal the title, artists, album, ISRC, duration and artwork URL.

Finding ids stays with `canon tidal-get /v1/search/tracks query=...`: picking the right version (single vs album vs remaster) is a judgement call for whoever builds the tape.

#### 2026-12-24T20:31:44Z

*kroq-lead · kind: move · from: hairy · to: shaving · thread: ksQQZHGbyGrdS1GeIU6gRfDfqZLOAMo5E5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
