---
id: canon-1fb0
title: 'TUI pass 3, step 1: one protocol behind every interface'
status: shorn
type: task
priority: 2
created: '2026-11-27T00:25:43Z'
updated: '2026-11-27T01:08:02Z'
parent: canon-3c5e
tags:
- api
---

[The third pass](/doks/design/tui-places.md), steps 1 (and Decisions 7). Streamed replies (more: true; the last says done), a track detail op, service links in views (built by the daemon), and a test that canon control reaches every op. Gathers [canon-2b75](/canon/yaks/2b/canon-2b75.md).

#### 2026-11-27T00:27:43Z

*herd-player · kind: move · from: hairy · to: shaving · thread: ksQQ8ThW0PX0SAyxtEBqIr2N1ZLOAHSsupIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-27T00:31:32Z

*herd-player*

Batch (herd-player), base canon 5572553, both on claude-sonnet-5-5: proto-stream → [canon-9cc1](/canon/yaks/9c/canon-9cc1.md) (streamed replies, search everywhere; test daemon 7397/7349), proto-detail → [canon-bfe6](/canon/yaks/bf/canon-bfe6.md) (track detail op, service links, control coverage; 7398/7348). Shared files: message.rs and view.rs (each adds its own variants/fields; a textual merge expected).

#### 2026-11-27T00:45:51Z

*herd-player*

Both workers stopped at ~00:40 UTC on a full disk (/System/Volumes/Data 100%, ~120 MiB free); neither committed. Coordinator ran cargo clean in its own canon checkout (23 GB build cache) → 71 GiB free, and sent both back to finish. Lesson for briefs: a parallel workspace build needs several GB per clone (aws-lc-sys, boring-sys2); check df before fanning out.

[live1](canon-1fb0/live1.log)

#### 2026-11-27T01:05:35Z

*herd-player*

Step 1's two halves are landed and pushed ([canon-9cc1](/canon/yaks/9c/canon-9cc1.md), [canon-bfe6](/canon/yaks/bf/canon-bfe6.md)). Live evidence: [live1.log](canon-1fb0/live1.log). The TUI shows search partials as they arrive; the pane will use track details and links in step 3.

#### 2026-11-27T01:08:02Z

*herd-player · kind: move · from: shaving · to: shorn · thread: ksQQ8ThW0PX0SAyxtEBqIr2N1ZLOAHSsupIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn
