---
id: canon-9c5d
title: 'Playlist management: TUI parity for rename, delete, true duplicate, and live refresh'
status: shorn
type: task
priority: 1
created: '2026-10-01T13:07:37Z'
updated: '2026-10-01T13:39:25Z'
parent: canon-65f7
tags:
- tui
- library
---

Found while reviewing [canon-5fe5](/canon/yaks/5f/canon-5fe5.md): the TUI's playlist actions ([canon-e55d](/canon/yaks/e5/canon-e55d.md)) are missing several pieces the daemon API already supports, and one UI mechanism needed by more than one of them. None of this needs a canon-core/canon-library/canon-api change -- playlist_delete and playlist_rename already exist as ops; this is TUI wiring plus one small generalization (a reusable text prompt) that rename and a fixed 'copy' both need.

Splitting into: (1) a reusable text-prompt widget (today's self.input is hardwired to search), (2) rename a local playlist, (3) delete a local playlist with confirmation ([canon-5fe5](/canon/yaks/5f/canon-5fe5.md)), (4) copying a local playlist should ask for a new name instead of silently colliding on the same one, (5) the current page refreshes after any action that changes what it's showing (copy/merge/create already silently go stale; rename/delete will too once built). (1) blocks (2) and (4). Creating a brand-new empty playlist from the TUI (today only canon control's 'pl new' can) is a related gap, not asked for -- left as an optional, low-priority sibling.

#### 2026-10-01T13:39:25Z

*Joel Webber*

All six children shorn in one serial lane (commit f951da1/18f0ce5): [canon-4c6e](/canon/yaks/4c/canon-4c6e.md) (text prompt), [canon-28ff](/canon/yaks/28/canon-28ff.md) (reload in place), [canon-5fe5](/canon/yaks/5f/canon-5fe5.md) (delete with confirm), [canon-2175](/canon/yaks/21/canon-2175.md) (rename), [canon-ef86](/canon/yaks/ef/canon-ef86.md) (duplicate asks for a name), [canon-581d](/canon/yaks/58/canon-581d.md) (new empty playlist, taken as a bonus). Verified live against the real daemon and library (test daemon on 7399, shared state dir, Joel's 7345 untouched): pl before/after the whole N/R/c/D/D sequence came back byte-identical. 36 tests in canon-tui, green bar clean.