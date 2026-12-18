---
id: canon-a778
title: Seeking on the Samsung TV loses the connection ("unsupported format")
status: shorn
type: bug
priority: 2
created: '2026-12-18T02:10:13Z'
tags:
- dlna
verify: cargo test -p canon-sink stream_server
---

Split from [canon-7de0](/canon/yaks/7d/canon-7de0.md). On the Samsung QN95BA 55 (DLNA, `192.168.0.117:9197`), seeking within a track often loses the session, and the TV shows "unsupported format".

A DLNA seek hands the TV a new stream that starts at the seek point. The TV's complaint points at that stream's start: check what the first bytes look like (FLAC header/STREAMINFO, the replayed header + live edge in `stream_server`) and how it differs from a track's start. Also check what the TV probes first: it opens and drops two connections before the real fetch.

#### 2026-12-18T02:20:49Z

*dlna-7de0 · kind: move · from: hairy · to: shaving · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-18T02:21:04Z

*dlna-7de0*

Tried to reproduce on the TV; no luck so far.

- **Serve mode** (test daemon on `:7399`, `--lan-port 7347`): 4 seeks, two of them 3s apart. Every one went `TRANSITIONING`, then `PLAYING` on the new stream within about 2s, with no session lost.
- **Remote player** (`canon player --connect 127.0.0.1:7399 --player t7de0 --headless --lan-port 7348`, the same setup as Joel's): the same script, same clean result.
- A `curl` watcher polling the TV's state every 0.2s confirms it was on our stream throughout.

What Joel's failures look like in his player log (`canon.log`, 02:05:55 and 02:07:13 to 02:07:37):

- After a seek, the TV's real fetch of the new stream ends at once, with `ended_by_us=true` and `served=0` (once `10150`). Something on our side closed or finished the new stream right after it was opened: it got a header and nothing more, which fits "unsupported format".
- About 30s later, the next load's `SetAVTransportURI` gets a 500, and the session is lost. By then the TV is probably sitting in its error state.

Hypotheses not yet checked:

1. A seek at or past the end of the track feeds nothing, so the stream is finished at once.
2. In the remote player, the re-fetch from the server for the seek fails or ends immediately.
3. Several seeks in quick succession (for example a key held down in the TUI) open streams faster than `KEEP_STREAMS = 2` keeps them.

Need from Joel: how he seeks (TUI key? held? how far into the track?), and his server's output around 02:05:55 and 02:07:13.

Also seen once: on switching to the TV while it was paused on another controller's stream, `Play` was refused and the state check didn't cover it (02:11:49 in a test). It didn't recur on a retry. Commit `97b3bab` puts the renderer's state in that error from now on.

#### 2026-12-18T02:21:05Z

*dlna-7de0 · kind: ask · needs: human*

asked: needs human

Couldn't reproduce (seeks are clean in both serve and remote-player modes, see the last note). How were you seeking: TUI keys, held down, how far into the track? And does your server's output show anything around 02:05:55 and 02:07:13-02:07:37 UTC?

#### 2026-12-18T02:30:03Z

*Joel Webber · kind: answer · needs: agent*

I'm seeking simply by clicking the timeline in the player TUI. If I seek a short distance, it often works, but if I jump significantly, it usually dies, with the Samsung saying "This file format is not supported". The server logs around one of these failed jumps just look like a pause:
```
2026-12-18T02:27:33.391615Z  INFO canon::players: player state player=default seq=59 state=Playing position_ms=34452
2026-12-18T02:27:33.471905Z  INFO canon::players: player state player=default seq=60 state=Loading position_ms=34531
2026-12-18T02:27:33.531035Z  INFO canon::audio: streaming "Castle in the Mist & You Were There (from ICO) - Instrumental Version" from tidal:220705041 (flac 16/44.1 kHz) at 267.763s
2026-12-18T02:27:33.573311Z  INFO canon::players: player state player=default seq=61 state=Loading position_ms=267586
2026-12-18T02:27:33.795926Z  INFO canon::players: player state player=default seq=61 state=Loading position_ms=267586
2026-12-18T02:27:34.274380Z  INFO canon::players: player state player=default seq=61 state=Loading position_ms=267586
2026-12-18T02:27:34.777200Z  INFO canon::players: player state player=default seq=61 state=Loading position_ms=267586
2026-12-18T02:27:35.274101Z  INFO canon::players: player state player=default seq=61 state=Loading position_ms=267586
```

The only thing I see in the server logs around `02:07:13-02:07:37 UTC` are some discontinuities (presumably from seeking) with echoes of the track being played. What's weird, though, is that the track names don't match what was actually playing -- I had stopped my `canon player` that was playing things like _Vignette: Panacea_, but that's the name I'm seeing in the logs at these times, even though I was actually hearing _Backstabber_ on the Samsung TV:
```
2026-12-18T02:07:04.385134Z  INFO canon::players: player state player=default seq=31 state=Playing position_ms=28331
2026-12-18T02:07:04.590874Z  INFO canon::players: player state player=default seq=32 state=Loading position_ms=28536
2026-12-18T02:07:04.626940Z  INFO canon::players: player state player=default seq=32 state=Loading position_ms=28536
2026-12-18T02:07:04.640560Z  INFO canon::audio: streaming "Vignette: Panacea" from tidal:382978058 (flac 24/44.1 kHz) at 57.949s
2026-12-18T02:07:04.742384Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:06.107502Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:06.134578Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:06.630844Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:07.121906Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:07.628647Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:08.117840Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:08.616797Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:09.120221Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:09.623444Z  INFO canon::players: player state player=default seq=33 state=Loading position_ms=55913
2026-12-18T02:07:10.121793Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=55913
2026-12-18T02:07:10.134936Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=55926
2026-12-18T02:07:10.385732Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=56176
2026-12-18T02:07:10.623161Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=56352
2026-12-18T02:07:10.635306Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=56364
2026-12-18T02:07:10.885204Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=56614
2026-12-18T02:07:11.130365Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=57040
2026-12-18T02:07:11.135743Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=57045
2026-12-18T02:07:11.386522Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=57296
2026-12-18T02:07:11.632679Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=57552
2026-12-18T02:07:11.635072Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=57555
2026-12-18T02:07:11.886203Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=57806
2026-12-18T02:07:12.122671Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=58067
2026-12-18T02:07:12.135867Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=58081
2026-12-18T02:07:12.385097Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=58330
2026-12-18T02:07:12.624545Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=58624
2026-12-18T02:07:12.635617Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=58635
2026-12-18T02:07:12.885046Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=58885
2026-12-18T02:07:13.121844Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=59178
2026-12-18T02:07:13.135070Z  INFO canon::players: player state player=default seq=34 state=Playing position_ms=59191
2026-12-18T02:07:13.152401Z  INFO canon::players: player state player=default seq=35 state=Loading position_ms=59207
2026-12-18T02:07:13.201937Z  INFO canon::audio: streaming "Vignette: Panacea" from tidal:382978058 (flac 24/44.1 kHz) at 98.704s
2026-12-18T02:07:13.233416Z  INFO canon::players: player state player=default seq=36 state=Loading position_ms=95851
2026-12-18T02:07:13.620524Z  INFO canon::players: player state player=default seq=36 state=Loading position_ms=95851
2026-12-18T02:07:14.122377Z  INFO canon::players: player state player=default seq=37 state=Playing position_ms=95851
2026-12-18T02:07:14.134762Z  INFO canon::players: player state player=default seq=37 state=Playing position_ms=95863
```

#### 2026-12-18T02:41:56Z

*Joel Webber*

More data: I just restarted both serve/player, and seeking *does* seem to be working relatively more often. A seek or track change takes approximately 5s to be reflected on the TV, but often works fine, though the logs appear out of sync right after the track changes (eg, seek near-end; picks up after ~5s; wait for track audio to change -> logs show previous track for 5-10s before catching up).

But it's still dropping the connection after some long seeks. Here's one example from the server logs:
```
2026-12-18T02:34:53.193214Z  INFO canon::players: player state player=default seq=20 state=Playing position_ms=11402
2026-12-18T02:34:53.193257Z  INFO canon::players: player state player=default seq=20 state=Playing position_ms=11452
2026-12-18T02:34:53.235613Z  INFO canon::players: player state player=default seq=21 state=Loading position_ms=11494
2026-12-18T02:34:53.286923Z  INFO canon::audio: streaming "Migration" from tidal:324269943 (flac 24/48 kHz) at 100.552s
2026-12-18T02:34:53.451029Z  INFO canon::players: player state player=default seq=22 state=Loading position_ms=98133
2026-12-18T02:34:53.688926Z  INFO canon::players: player state player=default seq=22 state=Loading position_ms=98133
2026-12-18T02:34:54.196748Z  INFO canon::players: player state player=default seq=22 state=Loading position_ms=98133
```

And the UI after it drops connection:
```
 … Migration — Guillaume Ferran · Jusant (Original Game Soundtrack)
   1:38 ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━─────── 1:50
```

Also note that there's no longer any error dialog on the TV when it disconnects, and the server stops emitting logs at `position_ms=98333`. Previously it would get stuck, but continue to emit logs at a fixed time, as though it still *thought* it was playing, but not advancing.

#### 2026-12-18T02:54:19Z

*dlna-7de0 · kind: pickup*

picked up

Found it from Joel's answer: the long seeks land near the end of the track.

#### 2026-12-18T02:54:20Z

*dlna-7de0*

## Cause

The failing seeks land near the end of the track. Joel's server log shows `Migration` sought to 100.5s of 110s.

- The network feed runs up to `NETWORK_LEAD` (10s) ahead of realtime as soon as a load starts.
- `StreamBroadcaster::push` handed each chunk only to whoever was subscribed at that moment.
- The TV fetches a second or more after the load, after two probing connections.

So every load lost its opening seconds. A seek with less than about 10s left lost all of its audio: the stream was finished before the TV's real fetch arrived. The fetch got a FLAC header and an immediate end (`served=0 ended_by_us=true`), and the TV said "This file format is not supported".

My first repro attempts seeked early in the track, which is why they were clean. One near-end attempt also seeked past the end, because Backstabber is 4:07, not the length I had assumed.

Reproduced on the old build: after seeking with about 20s left, the TV played stream 2 for less than a second, went `STOPPED`, and canon skipped to the next track.

## Fix (`436e3f6`)

Pushed chunks are now kept, bounded by the ring's capacity, until a subscriber reads one off the live edge. A new subscriber gets them after the header and before the edge. Probes that read nothing don't use them up, and a joiner beside a consumer that is reading still gets only the edge.

New unit tests in `stream_server.rs`:

- `chunks_pushed_before_anyone_subscribes_reach_the_first_subscriber`
- `a_stream_fed_in_full_before_the_fetch_still_serves_its_audio`
- `a_probe_that_reads_nothing_leaves_the_audio_for_the_real_fetch`
- `unheard_chunks_are_bounded_by_the_ring_capacity`

## On the TV (new build)

- Serve mode: seeked to 3:45 of 4:07. The TV played the rest of the track on one stream and flowed into the next track, with no `STOPPED`.
- Remote player (`canon player` against a test serve, Joel's setup): seeked +150, then +60 to 3:44, played through 4:06 into "Army of Me", then +120 and -100. Every load went `TRANSITIONING` then `PLAYING`, with no session lost.

Green bar: fmt clean; tests 504 passed, 0 failed; build OK. clippy has only the 2 warnings that were already there (`firewall.rs` dead code on macOS tests).

Installed to `~/.cargo/bin/canon` at 21:54 local.

Side effect: a track start or seek no longer silently skips the first second or so of audio, on Cast as well as DLNA.

#### 2026-12-18T03:06:24Z

*dlna-7de0*

Joel confirmed on the TV with the 21:54 build: long seeks now work, and a seek takes well under a second to land, down from about 5s. Before the fix the TV got the header and then audio only at realtime, so its pre-roll buffer filled at 1x. Now it gets the up-to-10s lead in one burst.

#### 2026-12-18T03:06:33Z

*dlna-7de0 · kind: verify · result: pass*

verify: `cargo test -p canon-sink stream_server` -> PASS (exit 0)

#### 2026-12-18T03:06:33Z

*dlna-7de0 · kind: move · from: shaving · to: shorn · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-18T03:06:33Z

*dlna-7de0 · kind: change · section: fixed*

Seeking near the end of a track no longer drops a DLNA TV with "unsupported format", and every track start and seek on a network speaker keeps its first seconds of audio and starts in well under a second.
