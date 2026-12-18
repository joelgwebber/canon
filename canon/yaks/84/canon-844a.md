---
id: canon-844a
title: canon player ignores the server's per-output mode; DLNA shows no track length
status: shorn
type: bug
priority: 2
created: '2026-12-18T03:16:51Z'
tags:
- dlna
verify: cargo test -p canon-api --test control_plane executor && cargo test -p canon-daemon a_renderer_is_told && cargo test -p canon-sink metadata
---

Joel switched the Samsung QN95BA to `standard` in the TUI, and the art still didn't change at natural track ends.

Cause: `canon player` executes playback with built-in default settings (`Defaults` in `crates/canon-daemon/src/player.rs`), and the default output mode is `flow`. The server's per-output settings never reach it. The comment there says "flow mode off", which went stale when `flow` became the default.

Also: the DIDL canon hands a DLNA renderer has no `duration`, so the TV always shows a length of 0:00. In `standard` mode the stream has a length (the track minus where it starts), so we can give it.

#### 2026-12-18T03:16:55Z

*dlna-7de0 · kind: move · from: hairy · to: shaving · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-18T03:23:01Z

*dlna-7de0*

Fixed in `3e76767`; installed to `~/.cargo/bin/canon` at 22:22 local.

- New order `ExecutorOrder::Settings`. The server sends it as an executor attaches (before any effect) and after every successful `set_settings`. The player's store (`ServerSettings` in `player.rs`) holds what the server last sent.
- The controller hands the sink the stream's length (`stream_meta`): the track minus where the stream starts in `standard` mode, none in `flow` mode. DLNA puts it in `<res duration=...>`.

On the TV, with a test serve (`:7399`) and a test `canon player` (`--lan-port 7348`), and the Samsung on `standard` from the shared `settings.yaml`. The watcher's `GetPositionInfo` readings:

```text
22:20:17 TRANSITIONING .../stream/1.flac dur=0:04:07 Backstabber
22:20:26 TRANSITIONING .../stream/2.flac dur=0:00:19 Backstabber   (seek to 3:48)
22:20:46 PLAYING       .../stream/2.flac dur=0:00:19 rel=0:00:19.040
22:20:46 STOPPED
22:20:47 TRANSITIONING .../stream/3.flac dur=0:03:54 Army of Me    (natural end, new stream, new metadata and art)
```

A natural track end now gives the TV a new stream with the next track's title, art and length. There is about a 2s gap at the boundary, which is what `standard` mode trades for that.

Green bar: fmt clean; tests 507 passed, 0 failed; build OK. clippy has only the 2 warnings that were already there.

New tests:

- `an_executor_is_sent_the_servers_settings_and_their_changes` (canon-api)
- `a_renderer_is_told_the_length_of_the_stream_not_the_track` (controller)
- `metadata_carries_the_stream_length_when_there_is_one` (dlna)

#### 2026-12-18T03:23:04Z

*dlna-7de0 · kind: verify · result: pass*

verify: `cargo test -p canon-api --test control_plane executor && cargo test -p canon-daemon a_renderer_is_told && cargo test -p canon-sink metadata` -> PASS (exit 0)

#### 2026-12-18T03:23:10Z

*dlna-7de0 · kind: move · from: shaving · to: shorn · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-18T03:23:10Z

*dlna-7de0 · kind: change · section: fixed*

A remote `canon player` now honours the per-output flow/standard setting, so a TV in standard mode shows the right art on every track; DLNA TVs also show the track length.
