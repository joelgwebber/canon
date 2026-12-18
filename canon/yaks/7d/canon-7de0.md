---
id: canon-7de0
title: State bugs over DLNA connection to "Samsung QN95BA 55"
status: shorn
type: bug
priority: 2
created: '2026-12-18T01:31:29Z'
tags:
- dlna
verify: cargo test -p canon-sink a_refused_play_is_moot
---

Two issues:
- Album art shows up correctly on initial connection, but never updates afterwards.
- "Next track" advances the album art image on the device, then loses connection immediately.

Server logs around the point of connection loss:
```
2026-12-18T01:27:35.346221Z  INFO canon::players: player state player=default seq=887 state=Playing position_ms=141105
2026-12-18T01:27:35.383633Z  INFO canon::players: player state player=default seq=887 state=Playing position_ms=141173
2026-12-18T01:27:35.522570Z  INFO canon::players: player state player=default seq=888 state=Loading position_ms=0
2026-12-18T01:27:35.649269Z  INFO canon_librespot: spotify: Rebuild, Renew as OGG_VORBIS_320 (offered [OGG_VORBIS_320, OGG_VORBIS_160, OGG_VORBIS_96, AAC_24])
2026-12-18T01:27:35.885486Z  INFO canon::players: player state player=default seq=888 state=Loading position_ms=0
2026-12-18T01:27:35.891394Z  INFO canon::audio: streaming "Rebuild, Renew" from spotify:2AlczmqF0FLnP9HAOGslfQ (vorbis 44.1 kHz) at 0ns
2026-12-18T01:27:36.000697Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-18T01:27:36.001103Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-18T01:27:36.010072Z  INFO canon::players: player state player=default seq=889 state=Loading position_ms=0
2026-12-18T01:27:37.320935Z  INFO canon::players: player state player=default seq=890 state=Loading position_ms=0
2026-12-18T01:27:37.350701Z  INFO canon_librespot: spotify: Rebuild, Renew as OGG_VORBIS_320 (offered [OGG_VORBIS_160, OGG_VORBIS_320, AAC_24, OGG_VORBIS_96])
2026-12-18T01:27:37.420898Z  INFO canon::audio: streaming "Rebuild, Renew" from spotify:2AlczmqF0FLnP9HAOGslfQ (vorbis 44.1 kHz) at 0ns
2026-12-18T01:27:37.425697Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-18T01:27:37.425736Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-18T01:27:37.514114Z  INFO canon::players: player state player=default seq=891 state=Playing position_ms=0
2026-12-18T01:27:37.514173Z  INFO canon::players: player state player=default seq=891 state=Playing position_ms=0
2026-12-18T01:27:37.595846Z  INFO canon::players: player state player=default seq=891 state=Playing position_ms=81
2026-12-18T01:27:37.764477Z  INFO canon::players: player state player=default seq=891 state=Playing position_ms=248
```

#### 2026-12-18T01:39:05Z

*delta:ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA · kind: move · from: hairy · to: shaving · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-18T01:39:13Z

*dlna-7de0*

Diagnosis: the connection loss is the TV refusing `Play` after a track change, not a network drop.

- The client log (`~/Library/Application Support/canon/logs/canon.log`, the `canon player` on the Mac) shows every track change on this TV, natural or `next`, ending in `renderer session lost: sink: dlna Play: The control point responded with status code 500` (01:12:22, 01:16:44, 01:27:37), then fallback to local.
- Reproduced by hand with curl against `192.168.0.117:9197`: `SetAVTransportURI` while `PLAYING` is accepted, the TV goes `TRANSITIONING` (actions: `Stop` only), and `Play` answers HTTP 500 with UPnP fault `701 Transition not available`. Left alone, the TV goes `PLAYING` by itself about 4s later.
- From `STOPPED` (a fresh connection) `Play` is accepted, which is why the first track always works.
- rupnp drops the fault body of any non-200 reply, so canon only ever sees "status code 500", never the 701.

Fix direction: a `Play` refused while the renderer is already `TRANSITIONING`/`PLAYING` is not a failed load; the poll and the consumer watchdog decide what happens next.

#### 2026-12-18T01:46:36Z

*dlna-7de0*

Fix committed in the code repo's `main` as `22f217e` (in the Delta worktree; not yet in `~/src/canon`): [load_and_play](code:crates/canon-sink/src/dlna.rs#L293-L325). When `Play` is refused, it reads `GetTransportInfo`, and `TRANSITIONING`/`PLAYING` counts as success.

Live check against the TV: a test daemon on `127.0.0.1:7399`, `--lan-port 7347`, player `t7de0`, with Joel's player paused first. It covered selecting the TV from `PAUSED_PLAYBACK`, `next`, a seek, a natural track end into the next track, another `next`, then pause, play, seek and pause.

```text
01:41:47 DEBUG dlna Play refused while the renderer starts by itself ... state=Some("TRANSITIONING")
01:42:22 DEBUG dlna Play refused while the renderer starts by itself ... state=Some("TRANSITIONING")
01:43:02 DEBUG dlna Play refused while the renderer starts by itself ... state=Some("TRANSITIONING")
renderer session lost: 0 occurrences
```

After the transitions, the TV's `GetPositionInfo` reports `Glory Box` with the new album's `albumArtURI` and our new stream URI, and it is `PLAYING`. During the transition the stale `TrackURI` never caused a false takeover.

Green bar: fmt clean; tests 500 passed, 0 failed; build OK. clippy shows 2 warnings that were there before this change (dead code in `firewall.rs` on the macOS test target), none from this one.

Not verified: whether the TV *displays* the new art. The metadata is right; only someone at the TV can confirm it.

#### 2026-12-18T01:46:36Z

*dlna-7de0 · kind: ask · needs: human*

asked: needs human

Play-refusal fix is in (22f217e). With the fix running, does the TV's album art now change on each track (both next and a natural track end)? The metadata it reports is right; I can't see the screen. If yes, this can be shorn; if not, art is a separate display-side issue.

#### 2026-12-18T02:08:43Z

*Joel Webber · kind: answer · needs: agent*

Good news: Next/prev now seem to work properly on the Samsung device.
Better news: The album art updates when I change tracks manually.

But unfortunately:
- When we move from one track to the next *without* skipping, the album art remains stuck.
- When I change positions *within* a track, it often loses connection (the Samsung displays an "unsupported format" error, so maybe something to do with stream integrity?)

#### 2026-12-18T02:10:00Z

*dlna-7de0 · kind: pickup*

picked up

Shearing this for the Play-refusal fix (confirmed on the TV); the two remaining issues go to new yaks.

#### 2026-12-18T02:10:04Z

*dlna-7de0 · kind: verify · result: pass*

verify: `cargo test -p canon-sink a_refused_play_is_moot` -> PASS (exit 0)

#### 2026-12-18T02:10:18Z

*dlna-7de0*

Done: next/prev and track changes no longer drop the Samsung TV (confirmed by Joel on the TV). Fix in 22f217e; evidence in the earlier note; verify PASS. Remaining issues moved to [canon-c9d7](/canon/yaks/c9/canon-c9d7.md) (art stuck on natural advance) and [canon-a778](/canon/yaks/a7/canon-a778.md) (seek loses the connection).

#### 2026-12-18T02:10:20Z

*dlna-7de0 · kind: move · from: shaving · to: shorn · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-18T02:10:20Z

*dlna-7de0 · kind: change · section: fixed*

DLNA renderers that start a new track by themselves (Samsung TVs) no longer drop the session on every track change.
