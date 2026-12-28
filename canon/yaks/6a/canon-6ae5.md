---
id: canon-6ae5
title: Streaming failures on my laptop
status: shorn
type: bug
priority: 2
created: '2026-12-28T16:21:59Z'
verify: cargo test -p canon-audio
---

I'm guessing it stems from some sort of unhandled auth failure?

Logs from recent failures on host `joel` (MacBook Pro):
```
2026-12-28T16:18:02.852981Z  INFO canon::players: player state player=default seq=597 state=Loading position_ms=0
2026-12-28T16:18:02.859597Z  INFO canon_librespot: spotify: the session was closed; signing in again
2026-12-28T16:18:03.093593Z  INFO librespot_core::session: Connecting to AP "ap-gue1.spotify.com:4070"
2026-12-28T16:18:03.249218Z  INFO librespot_core::session: Authenticated as 'joelgwebber' !
2026-12-28T16:18:03.250505Z  INFO librespot_core::spclient: Resolved "gue1-spclient.spotify.com:443" as spclient access point
2026-12-28T16:18:03.250522Z  INFO librespot_core::session: Country: "US"
2026-12-28T16:18:03.319479Z  INFO canon::players: player state player=default seq=598 state=Loading position_ms=0
2026-12-28T16:18:03.615346Z  INFO canon_librespot: spotify: Powerslave (2015 Remaster) as OGG_VORBIS_320 (offered [OGG_VORBIS_96, AAC_24, OGG_VORBIS_160, OGG_VORBIS_320])
2026-12-28T16:18:03.782230Z  INFO canon::audio: streaming "Powerslave (Remastered 2015)" from spotify:70wXUzmg3tk3Ci2Ixg1YwO (vorbis 44.1 kHz) at 0ns
2026-12-28T16:18:03.786594Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-28T16:18:03.786714Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-28T16:18:08.774485Z  INFO canon::players: player state player=default seq=599 state=Loading position_ms=0
2026-12-28T16:18:08.850296Z  INFO canon_librespot: spotify: Powerslave (2015 Remaster) as OGG_VORBIS_320 (offered [OGG_VORBIS_320, OGG_VORBIS_160, OGG_VORBIS_96, AAC_24])
2026-12-28T16:18:08.913565Z  INFO canon::audio: streaming "Powerslave (Remastered 2015)" from spotify:70wXUzmg3tk3Ci2Ixg1YwO (vorbis 44.1 kHz) at 0ns
2026-12-28T16:18:08.914995Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-28T16:18:08.915072Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-28T16:18:19.169206Z  INFO canon::players: player state player=default seq=600 state=Loading position_ms=0
2026-12-28T16:18:19.236483Z  INFO canon_librespot: spotify: Right In Front of Me as OGG_VORBIS_320 (offered [OGG_VORBIS_96, OGG_VORBIS_160, OGG_VORBIS_320, AAC_24])
2026-12-28T16:18:19.395715Z  INFO canon::audio: streaming "Right In Front of Me" from spotify:65NfSqmYpJV5soI2JuwiD8 (vorbis 44.1 kHz) at 0ns
2026-12-28T16:18:19.421397Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-28T16:18:19.421436Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-28T16:18:29.021639Z  INFO canon::players: player state player=default seq=601 state=Loading position_ms=0
2026-12-28T16:18:29.095502Z  INFO canon_librespot: spotify: Right In Front of Me as OGG_VORBIS_320 (offered [AAC_24, OGG_VORBIS_160, OGG_VORBIS_96, OGG_VORBIS_320])
2026-12-28T16:18:29.221084Z  INFO canon::players: player state player=default seq=601 state=Loading position_ms=0
2026-12-28T16:18:29.424875Z  INFO canon::audio: streaming "Right In Front of Me" from spotify:65NfSqmYpJV5soI2JuwiD8 (vorbis 44.1 kHz) at 0ns
2026-12-28T16:18:29.536508Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-28T16:18:29.536611Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-28T16:18:29.625199Z  INFO canon::players: player state player=default seq=602 state=Loading position_ms=0
2026-12-28T16:18:30.095655Z  INFO canon::players: player state player=default seq=602 state=Loading position_ms=0
2026-12-28T16:18:30.627374Z  INFO canon::players: player state player=default seq=602 state=Loading position_ms=0
2026-12-28T16:18:31.118477Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=0
2026-12-28T16:18:31.124205Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=5
2026-12-28T16:18:31.374123Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=255
2026-12-28T16:18:31.624275Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=505
2026-12-28T16:18:31.632317Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=513
2026-12-28T16:18:31.873098Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=754
2026-12-28T16:18:32.115041Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=997
2026-12-28T16:18:32.123349Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=1005
2026-12-28T16:18:32.374410Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=1256
2026-12-28T16:18:32.600865Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=1482
2026-12-28T16:18:32.624187Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=1505
2026-12-28T16:18:32.873923Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=1755
2026-12-28T16:18:33.123696Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=2005
2026-12-28T16:18:33.157901Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=2039
2026-12-28T16:18:33.374232Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=2255
2026-12-28T16:18:33.603452Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=2484
2026-12-28T16:18:33.624617Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=2506
2026-12-28T16:18:33.873528Z  INFO canon::players: player state player=default seq=603 state=Playing position_ms=2755
2026-12-28T16:18:33.890925Z  INFO canon::players: player state player=default seq=604 state=Loading position_ms=2772
2026-12-28T16:18:33.958043Z  INFO canon_librespot: spotify: Right In Front of Me as OGG_VORBIS_320 (offered [AAC_24, OGG_VORBIS_320, OGG_VORBIS_96, OGG_VORBIS_160])
2026-12-28T16:18:34.027038Z  INFO canon::audio: streaming "Right In Front of Me" from spotify:65NfSqmYpJV5soI2JuwiD8 (vorbis 44.1 kHz) at 2.772s
2026-12-28T16:18:34.028103Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-28T16:18:34.028123Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-28T16:18:44.753381Z  WARN canon_core::player: skipping "Right In Front of Me": unsupported output format: device has no f32 output config for 2 channels
2026-12-28T16:18:44.754308Z  INFO canon::players: player state player=default seq=605 state=Loading position_ms=0
2026-12-28T16:18:44.830092Z  INFO canon_librespot: spotify: Welcome Home (Sanitarium) (Remastered) as OGG_VORBIS_320 (offered [OGG_VORBIS_160, OGG_VORBIS_96, OGG_VORBIS_320, AAC_24])
2026-12-28T16:18:44.907549Z  INFO canon::audio: streaming "Welcome Home (Sanitarium) [Remastered]" from spotify:4TktvZTsMoFukiim1otMtr (vorbis 44.1 kHz) at 0ns
2026-12-28T16:18:44.907975Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-28T16:18:44.907996Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-28T16:18:52.223717Z  INFO canon::players: player state player=default seq=606 state=Idle position_ms=0
2026-12-28T16:18:59.807896Z  INFO canon_api::server: a player connected to carry out playback player=default
2026-12-28T16:19:03.124597Z  INFO canon::players: player state player=default seq=607 state=Loading position_ms=0
2026-12-28T16:19:03.187686Z  INFO canon_librespot: spotify: Welcome Home (Sanitarium) (Remastered) as OGG_VORBIS_320 (offered [AAC_24, OGG_VORBIS_160, OGG_VORBIS_320, OGG_VORBIS_96])
2026-12-28T16:19:03.297700Z  INFO canon::audio: streaming "Welcome Home (Sanitarium) [Remastered]" from spotify:4TktvZTsMoFukiim1otMtr (vorbis 44.1 kHz) at 0ns
2026-12-28T16:19:03.298795Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-28T16:19:03.298829Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-28T16:19:13.879744Z  WARN canon_core::player: skipping "Welcome Home (Sanitarium) [Remastered]": unsupported output format: device has no f32 output config for 2 channels
2026-12-28T16:19:13.880910Z  INFO canon::players: player state player=default seq=608 state=Loading position_ms=0
2026-12-28T16:19:13.916998Z  INFO canon_librespot: spotify: Through Different Eyes as OGG_VORBIS_320 (offered [OGG_VORBIS_96, OGG_VORBIS_160, AAC_24, OGG_VORBIS_320])
2026-12-28T16:19:14.023111Z  INFO canon::audio: streaming "Through Different Eyes" from spotify:3gBKEmKZYAEltFC1Gt7WsD (vorbis 44.1 kHz) at 0ns
2026-12-28T16:19:14.025245Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-28T16:19:14.025322Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-28T16:19:24.554275Z  WARN canon_core::player: skipping "Through Different Eyes": unsupported output format: device has no f32 output config for 2 channels
2026-12-28T16:19:24.555654Z  INFO canon::players: player state player=default seq=609 state=Loading position_ms=0
2026-12-28T16:19:24.601017Z  INFO canon_librespot: spotify: One World as OGG_VORBIS_320 (offered [AAC_24, OGG_VORBIS_320, OGG_VORBIS_96, OGG_VORBIS_160])
2026-12-28T16:19:24.889006Z  INFO canon::audio: streaming "One World" from spotify:01AesQFdVcV09AGmaRL9f1 (vorbis 44.1 kHz) at 0ns
2026-12-28T16:19:24.933595Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-28T16:19:24.933831Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-28T16:19:32.019843Z  INFO canon::players: player state player=default seq=610 state=Idle position_ms=0
^C2026-12-28T16:19:33.532570Z  INFO canon: shutdown signal received; stopping
```

#### 2026-12-28T16:35:52Z

*kroq-lead · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-28T16:41:05Z

*kroq-lead*

Diagnosis (not auth). The "session was closed; signing in again" line is routine and succeeded; every Spotify track resolved and began streaming. The failure is the local output open: choose_config (canon-audio/src/engine.rs) demanded a device config with exactly the TRACK channel count, with no remixing. On macOS cpal reports f32 with the device total output channels, so any default output whose channels and default format are not the track channel count failed with "device has no f32 output config for 2 channels". open_session then retried 40 x 250ms = 10s per track before the player skipped it, so a queue burned ~10s per track and went Idle. Fresh canon player processes failed too (16:18:59, 16:19:41), so it was the device, not a stale process. Ruled out: stale CoreAudio state in a long-lived process (a long-lived cpal probe followed default-device flips); a 4-channel aggregate default (its default format is stereo, so the old code coped).

#### 2026-12-28T16:41:05Z

*kroq-lead*

Fix: the device decides its channel count and the engine remixes to it. New remix.rs (mono->stereo duplicates, ->mono averages, otherwise channels keep their place and extras are silent); pick_config is a pure function (track channel count if offered, else the device default, else nearest it offers; track rate if run, else the default rate, else the highest offered), unit-tested for a mono track on stereo speakers, a stereo track on a 1-channel 16kHz call-mode headset, an 8-channel display, and the 4-channel aggregate. The UnsupportedFormat error now names the device and everything it offered; the first failed open logs a warning. Kept the 10s retry deliberately: after this change UnsupportedFormat only means the device offers no f32 at all (a profile switch or display wake can look like that for a moment), and skipping a queued track on a glitch is worse than a short stall.

#### 2026-12-28T16:41:05Z

*kroq-lead*

Evidence on the laptop that exhibited it. cargo test -p canon-audio: 25 unit tests pass (12 new). Before: aac_plain.m4a (mono) on the built-in speakers sat in loading for 10s then error. After: plays 0 -> ended at 2.043s (exact), as do a 6-channel FLAC (3.000s) and a stereo FLAC (4.000s, no remix logged); the ignored recovery test forced_reopen_keeps_playing passes with a mono source (reopen + remix). Through canon serve on --bind 127.0.0.1:7399 with sink local, the Spotify track from the log (Right In Front of Me) plays, seeks to 60s, pauses and resumes with no engine warnings. NOT verified: the original failing state itself. Every device here is 2-channel now, so a 1-channel call-mode headset or 8-channel sink could only be covered by unit tests. Left Shaving rather than shorn: needs Joel to play to the real device that failed (see what the log says about it).

#### 2026-12-28T16:44:31Z

*kroq-lead · kind: verify · result: pass*

verify: `cargo test -p canon-audio` -> PASS (exit 0)

#### 2026-12-28T16:44:31Z

*kroq-lead*

Confirmed by Joel on the laptop that exhibited the failure: playback to the local output now works. Shearing on that plus the evidence in the notes above.

#### 2026-12-28T16:44:31Z

*kroq-lead · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn
