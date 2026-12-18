---
id: canon-c9d7
title: Samsung TV keeps the old album art when a track ends by itself
status: hairy
type: bug
priority: 2
created: '2026-12-18T02:10:12Z'
tags:
- dlna
---

Split from [canon-7de0](/canon/yaks/7d/canon-7de0.md). On the Samsung QN95BA 55 (DLNA, `192.168.0.117:9197`), album art changes when the track is changed by hand (next/prev), but stays on the old album when one track runs into the next.

Starting points:

- Natural advance may take a different path from a skip (gapless "next up" preloading in the controller), so check what DIDL the TV gets on that path, and when.
- The TV's own `GetPositionInfo` `TrackMetaData` after a natural advance shows whether the metadata or the TV's display is at fault.
