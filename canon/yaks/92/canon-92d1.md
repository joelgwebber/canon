---
id: canon-92d1
title: 'canon fetch: save a track''s original stream to a file'
status: shorn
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

#### 2026-12-24T20:36:39Z

*kroq-lead*

Done: `canon fetch <tidal|spotify> <id> --out <path>` ([fetch.rs](code:crates/canon-daemon/src/fetch.rs)).

It opens the track through the playback `Source` path from position zero, reads the stream to its end on a blocking thread, sniffs the container from the bytes, and writes through a `.part` file plus rename.

Live evidence (Joel's real Tidal and Spotify logins):

```text
$ canon fetch tidal 33348478 --out target/fetch/army
{"album":"Post","artists":["Björk"],"bit_depth":16,"bytes":27832863,"codec":"flac","container":"m4a","duration_ms":234000,"isrc":"GBBTF0200244","path":"target/fetch/army.m4a","sample_rate":44100,"served_quality":"LOSSLESS","service":"tidal","title":"Army of Me",...}
$ ffprobe army.m4a  -> flac in mp4, 44100 Hz, 16 bit, 234.33 s; ffmpeg full decode: no errors

$ canon fetch spotify 4uLU6hMCjMI75M1A2tKUQC --out target/fetch/sp
{"codec":"vorbis","container":"ogg","path":"target/fetch/sp.ogg","sample_rate":44100,...}
$ ffprobe sp.ogg -> vorbis 320k, 213.56 s; ffmpeg full decode: no errors
```

Green bar: fmt clean, test and build pass, two new unit tests on the sniffer. Clippy shows two dead-code warnings in `firewall.rs` (`Port`, `check`) on macOS test builds; that module is `cfg(any(linux, test))` and untouched here, so they predate this change.

Spotify gives no metadata yet (that needs the separate `spotify.web` catalog login); Tidal is the primary source for the mixtape.

#### 2026-12-24T20:36:40Z

*kroq-lead · kind: move · from: shaving · to: shorn · thread: ksQQZHGbyGrdS1GeIU6gRfDfqZLOAMo5E5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-24T20:36:40Z

*kroq-lead · kind: change · section: added*

`canon fetch <tidal|spotify> <id> --out <path>` saves a track's original stream to a local file and prints its metadata as JSON
