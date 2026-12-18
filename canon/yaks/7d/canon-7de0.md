---
id: canon-7de0
title: State bugs over DLNA connection to "Samsung QN95BA 55"
status: shaving
type: bug
priority: 2
created: '2026-12-18T01:31:29Z'
tags:
- dlna
---

Two issues:
- Album art shows up correctly on initial connection, but never updates afterwards.
- "Next track" advances the album art image on the device, then loses connection immediately.

Server logs around the point of connection loss:
```
2026-12-18T01:27:35.346221Z  INFO canon::players: player state player=default seq=887 state=Playing position_ms=141105
2026-12-18T01:27:35.383633Z  INFO canon::players: player state player=default seq=887 state=Playing position_ms=141173
2026-12-18T01:27:35.522570Z  INFO canon::players: player state player=default seq=888 state=Loading position_ms=0
2026-12-18T01:27:35.649269Z  INFO canon_librespot: spotify: Rebuild, Renew as OGG_VORBIS_320 (offered [OGG_VORBIS_320, OGG_VORBIS_160, OGG_VORBIS_96, AAC_24])
2026-12-18T01:27:35.885486Z  INFO canon::players: player state player=default seq=888 state=Loading position_ms=0
2026-12-18T01:27:35.891394Z  INFO canon::audio: streaming "Rebuild, Renew" from spotify:2AlczmqF0FLnP9HAOGslfQ (vorbis 44.1 kHz) at 0ns
2026-12-18T01:27:36.000697Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-18T01:27:36.001103Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-18T01:27:36.010072Z  INFO canon::players: player state player=default seq=889 state=Loading position_ms=0
2026-12-18T01:27:37.320935Z  INFO canon::players: player state player=default seq=890 state=Loading position_ms=0
2026-12-18T01:27:37.350701Z  INFO canon_librespot: spotify: Rebuild, Renew as OGG_VORBIS_320 (offered [OGG_VORBIS_160, OGG_VORBIS_320, AAC_24, OGG_VORBIS_96])
2026-12-18T01:27:37.420898Z  INFO canon::audio: streaming "Rebuild, Renew" from spotify:2AlczmqF0FLnP9HAOGslfQ (vorbis 44.1 kHz) at 0ns
2026-12-18T01:27:37.425697Z  INFO symphonia_format_ogg::demuxer: starting new physical stream
2026-12-18T01:27:37.425736Z  INFO symphonia_format_ogg::demuxer: selected vorbis mapper for stream with serial=0x0
2026-12-18T01:27:37.514114Z  INFO canon::players: player state player=default seq=891 state=Playing position_ms=0
2026-12-18T01:27:37.514173Z  INFO canon::players: player state player=default seq=891 state=Playing position_ms=0
2026-12-18T01:27:37.595846Z  INFO canon::players: player state player=default seq=891 state=Playing position_ms=81
2026-12-18T01:27:37.764477Z  INFO canon::players: player state player=default seq=891 state=Playing position_ms=248
```

#### 2026-12-18T01:39:05Z

*delta:ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA · kind: move · from: hairy · to: shaving · thread: ksQQiyL7bhhlQWWBOTDgVPEcpJLOAMA6yJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
