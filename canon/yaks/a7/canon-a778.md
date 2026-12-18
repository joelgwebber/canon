---
id: canon-a778
title: Seeking on the Samsung TV loses the connection ("unsupported format")
status: shaving
type: bug
priority: 2
created: '2026-12-18T02:10:13Z'
tags:
- dlna
needs: human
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
