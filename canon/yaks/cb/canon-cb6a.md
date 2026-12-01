---
id: canon-cb6a
title: Work out list/detail design and affordances
status: shorn
type: idea
priority: 3
created: '2026-11-21T19:42:43Z'
updated: '2026-11-27T02:49:43Z'
parent: canon-b3d3
tags:
- tui
---

The current structure's a little odd, and could use a coherence pass:
- `Enter` is *both* "play from here" and "open in pane", making it impossible to display a track's details without playing it immediately.
- The detail pane is unaffected by list selection, leading to weird states. Eg:
	- Select a playlist, and the detail shows its tracks. Switch to queue, library, et al and it still displays the playlist's track list, but there's no way to get back to it.
	- `Esc` does close whatever was in the detail panel, taking you back to the default "now playing".
- Now playing can't be selected, which is probably fine-ish? But it would be nice to

#### 2026-11-27T00:26:14Z

*herd-player*

Designed in [the third pass](/doks/design/tui-places.md) with Joel, 2026-11-21; built under its step yak (parent).

#### 2026-11-27T02:49:42Z

*herd-player*

Built by step 3 ([canon-b3d3](/canon/yaks/b3/canon-b3d3.md)): the pane follows the list's cursor, a detail for every kind (track, album, artist, playlist), Enter goes in, p plays. Evidence on [canon-b3d3](/canon/yaks/b3/canon-b3d3.md).

#### 2026-11-27T02:49:43Z

*herd-player · kind: move · from: hairy · to: shorn · thread: ksQQ8ThW0PX0SAyxtEBqIr2N1ZLOAHSsupIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn
