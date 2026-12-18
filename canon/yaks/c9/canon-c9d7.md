---
id: canon-c9d7
title: Samsung TV keeps the old album art when a track ends by itself
status: hairy
type: bug
priority: 2
created: '2026-12-18T02:10:12Z'
tags:
- dlna
needs: human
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
