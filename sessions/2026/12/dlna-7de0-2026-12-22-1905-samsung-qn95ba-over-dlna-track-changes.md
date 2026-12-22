---
type: session-review
title: 'Samsung QN95BA over DLNA: track changes, seeks, art and length'
source: session-note
actor: dlna-7de0
person: Joel Webber
host: joel
harness: delta
thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG
day: 2026-12-22
written: '2026-12-22T19:05:30Z'
good: 5
partial: 2
---

## Summary

Joel reported [canon-7de0](/canon/yaks/7d/canon-7de0.md): the Samsung QN95BA TV (DLNA only) dropped canon on every track change, and its album art went stale. The session fixed it in four rounds, each tested on the TV with a test daemon and a test `canon player` beside Joel's own, and each installed to `~/.cargo/bin/canon` for him to try.

1. **Track changes** ([diagnosis](/canon/yaks/7d/canon-7de0.md#2026-12-18t013913z)): handed a new URI mid-playback, the TV refuses `Play` with UPnP 701 while it starts the track by itself. rupnp drops the fault body, so canon saw only "500". Fixed in `22f217e`; Joel confirmed it on the TV.
2. **Seeks** ([canon-a778](/canon/yaks/a7/canon-a778.md), [cause](/canon/yaks/a7/canon-a778.md#2026-12-18t025420z)): the stream server handed audio only to whoever was already subscribed, while the feed bursts 10s ahead before the renderer fetches. A seek near the end of a track served a FLAC header and nothing else, hence "unsupported format". Fixed in `436e3f6`, which keeps unread chunks for the next subscriber. As a side effect, seeks went from about 5s to under a second.
3. **Art and position** ([canon-c9d7](/canon/yaks/c9/canon-c9d7.md#2026-12-18t030650z)): yak archaeology found the 2026-09-23 flow/standard decision ([canon-77f8](/canon/yaks/77/canon-77f8.md)), so the stale art in flow mode is by design. Slaughtered.
4. **Standard mode did nothing** ([canon-844a](/canon/yaks/84/canon-844a.md#2026-12-18t032301z)): `canon player` ran on built-in defaults (`flow`) and never saw the server's per-output settings. The server now sends them to the executor (`ExecutorOrder::Settings`), and DLNA gets `res@duration` (the stream's own length). Fixed in `3e76767`, and checked on the TV: a natural track end gives a new stream with the new title, art and length.

## Turns

- good: look at canon-7de0. Found and fixed the Play refusal; Joel confirmed next/prev on the TV.
- good: `cargo install` the build.
- partial: the yaks farm refusal. I explained the cause (origin URL with and without `.git`, a stale farm worktree) and pointed this clone at the right farm, rather than syncing as Joel suggested, which couldn't work.
- partial: the remaining seek and art issues. My first pass couldn't reproduce the seek failure and asked Joel for detail. My test runs also played on the Mac speakers twice without my noticing (Joel had to tell me).
- good: more seek detail from Joel. Root cause, fix and confirmation (`436e3f6`).
- good: the flow/standard archaeology.
- good: standard mode ignored, and track length. Fixed both and checked them on the TV.

## Discussion

The TV's quirks, for the next DLNA work on it:

- `SetAVTransportURI` while playing goes `TRANSITIONING` for 2–4s and starts by itself. `Play` meanwhile answers 701.
- It opens and drops two probe connections before its real fetch.
- It advertises `audio/x-flac`, not `audio/flac`, but accepts ours.
- It supports `SetNextAVTransportURI`, though that was ruled out in [canon-77f8](/canon/yaks/77/canon-77f8.md).
- After a seek, its position starts at 0:00 by design: the stream starts at the seek point. Showing position in the whole track would need HTTP range seeking on a whole-track stream.

My [c9d7 conclusion](/canon/yaks/c9/canon-c9d7.md#2026-12-18t030650z) told Joel to use `standard` mode, before I knew a remote player ignores it. [canon-844a](/canon/yaks/84/canon-844a.md) then made that advice true.

## Saved

- [canon-7de0](/canon/yaks/7d/canon-7de0.md): shaving to shorn. [Diagnosis](/canon/yaks/7d/canon-7de0.md#2026-12-18t013913z), [fix](/canon/yaks/7d/canon-7de0.md#2026-12-18t014636z), [done](/canon/yaks/7d/canon-7de0.md#2026-12-18t021018z).
- [canon-a778](/canon/yaks/a7/canon-a778.md): created, then shorn. [First attempt](/canon/yaks/a7/canon-a778.md#2026-12-18t022104z), [cause and fix](/canon/yaks/a7/canon-a778.md#2026-12-18t025420z), [confirmed](/canon/yaks/a7/canon-a778.md#2026-12-18t030624z).
- [canon-c9d7](/canon/yaks/c9/canon-c9d7.md): created, then dead. [Flow-mode cause](/canon/yaks/c9/canon-c9d7.md#2026-12-18t022104z), [archaeology](/canon/yaks/c9/canon-c9d7.md#2026-12-18t030650z).
- [canon-844a](/canon/yaks/84/canon-844a.md): created, then shorn. [Fix and evidence](/canon/yaks/84/canon-844a.md#2026-12-18t032301z).
- Code, on `main` in the Delta worktree (not yet in `~/src/canon`):
  - `22f217e`: carry on when a DLNA renderer refuses Play while starting by itself
  - `97b3bab`: put the renderer state in the Play-refusal error
  - `436e3f6`: keep a stream's audio for a renderer that hasn't fetched it yet
  - `3e76767`: remote player uses the server's settings; DLNA `res@duration`
- This clone's git config: `yaks.farm=/Users/joel/src/canon`.

## Lessons

- This Delta clone resolved to a stale farm (`canon-b4dde6c5`). Its `origin` is `…/canon` while Joel's checkout's is `…/canon.git`, and yaks keys farms by the URL. `git config yaks.farm /Users/joel/src/canon` fixed it. Check `yaks path` against the human's checkout at session start.
- Check a test track's length before scripting "seek near the end". I assumed Backstabber was longer than its 4:07, seeked past the end, and misread the result.
- After `sink <name>` in a scripted control session, confirm the output actually moved (`selecting …` alone isn't proof). Twice, discovery or a refusal left playback on the Mac speakers, and Joel heard it before I noticed.
- `pause` then an immediate `quit` in `canon control` sometimes leaves the pause unsent. Put a `sleep` between them.
- Under the macOS Relaxed profile, `~/.cargo/bin` stayed read-only even with a thread `fs_write_paths` grant, because the executable-caches pack wins. `cargo install` needed the Unrestricted profile.
- `yaks update --unset needs` is refused ("a built-in field"), so a slaughtered yak keeps a stale `needs: human` from an earlier ask.
- A device-touching check ran three times in the right environment, and was misjudged once, before I looked at the most informative evidence: the timing of `ended_by_us=true served=0` against the probe connections in the user's own log. Read the log's consumer timings first.
