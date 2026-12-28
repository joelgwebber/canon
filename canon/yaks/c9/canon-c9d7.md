---
id: canon-c9d7
title: Samsung TV keeps the old album art when a track ends by itself
status: dead
type: bug
priority: 2
created: '2026-12-18T02:10:12Z'
tags:
- dlna
needs: agent
---

Split from [canon-7de0](/canon/yaks/7d/canon-7de0.md). On the Samsung QN95BA 55 (DLNA, `192.168.0.117:9197`), album art changes when the track is changed by hand (next/prev), but stays on the old album when one track runs into the next.

Starting points:

- Natural advance may take a different path from a skip (gapless "next up" preloading in the controller), so check what DIDL the TV gets on that path, and when.
- The TV's own `GetPositionInfo` `TrackMetaData` after a natural advance shows whether the metadata or the TV's display is at fault.

#### 2026-12-18T02:21:04Z

*dlna-7de0*

Likely cause: this is what output mode `flow` does, and `flow` is the default. A natural advance joins the next track onto the same stream for a gapless join, so the TV is never handed new metadata. [OutputMode](code:crates/canon-core/src/settings.rs#L152-L163) says as much ("The renderer's own display shows the first track of the stream"). A skip starts a fresh stream, which is why its art is right.

Options:

- Switch this output to `standard` (the TUI's output-mode toggle). The art is right on every track, with a gap between tracks.
- Keep `flow`, and tell the renderer about each new track. The TV's AVTransport has `SetNextAVTransportURI`, but in flow mode there is no next URI to hand it, so this needs design.

#### 2026-12-18T02:21:05Z

*dlna-7de0 · kind: ask · needs: human*

asked: needs human

Is standard mode on the TV (art right, small gap between tracks) good enough, or should flow mode try to keep the TV's display current? Lean: standard for TVs, since a screen showing the wrong album is worse than a short gap.

#### 2026-12-18T03:06:50Z

*dlna-7de0*

## Archaeology: this was decided on purpose

[canon-77f8](/canon/yaks/77/canon-77f8.md) ("gapless and crossfade on network outputs"), decided with Joel on 2026-09-23:

- `flow`, the default, plays one continuous stream across tracks. It gives gapless and crossfade on every renderer, with "static device metadata".
- `standard` plays one stream per track. Its device metadata is right on display devices, with no gapless and no crossfade.
- Device-mediated gapless (`SetNextAVTransportURI`, the Cast queue) was dropped, and [canon-3aea](/canon/yaks/3a/canon-3aea.md) was slaughtered. Research showed it is unreliable across UPnP renderers ("gaps due to UPnP limitation", per the squeeze2upnp docs), and Cast has no native gapless at all.
- Per-track titles in flow mode could only come through ICY metadata, which renderers honour only for lossy codecs (MP3/AAC). Continuous FLAC therefore means static metadata.

[canon-7dc5](/canon/yaks/7d/canon-7dc5.md) repeats the limitation for Cast cover art.

## What it means on the Samsung

- Art and title stay on the first track of a flow stream until a seek or skip starts a new stream. Both protocols behave this way, since the Cast default receiver also shows only the LOAD metadata.
- Position on the TV resets to 0:00 on every seek, because the new stream starts at the seek point. Canon reads the TV's reports against that origin (settled architecture), so canon's own display is right.
- Length shows 0:00 because our DIDL `<res>` carries no `duration`. A flow stream has no single length to give, and a seek's stream is the remainder of the track.

The TV offers only DLNA (no Cast in discovery), so this affects DLNA displays, and Cast displays in flow mode.

Possible small follow-up, not done: in `standard` mode, give `<res duration=...>` the stream's own length (the track's duration minus the seek offset), so the TV shows a length that agrees with its own position.

Slaughtering as by design. Setting this output to `standard` is the switch for anyone who prefers the art to the gapless join.

#### 2026-12-18T03:06:51Z

*dlna-7de0 · kind: move · from: hairy · to: dead · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> dead

#### 2026-12-28T16:37:05Z

*kroq-lead · kind: answer · needs: agent*

Dead.
