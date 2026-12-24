//! `canon fetch`: save a track's stream, as the service serves it, to a local file
//! (canon-92d1). The stream is opened through the same path playback uses and copied from its
//! first byte to its last, unchanged, so an offline tool (an editor, a mixtape build) gets
//! exactly what canon would have played.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use canon_core::{Capability, Quality, ResolvedStream, SourceTrack};
use serde_json::json;

use crate::BoxError;

/// Which service a fetched id belongs to.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub(crate) enum FetchService {
    Tidal,
    Spotify,
}

/// Fetch `id` from `service` into `out` (its extension replaced by the one the bytes call for),
/// then print one JSON line describing what was written.
pub(crate) async fn run(
    state_dir: &Path,
    service: FetchService,
    id: &str,
    out: &Path,
    quality: Quality,
) -> Result<(), BoxError> {
    let (stream, served, track) = match service {
        FetchService::Tidal => open_tidal(state_dir, id, quality).await?,
        FetchService::Spotify => open_spotify(state_dir, id).await?,
    };
    let info = stream.info.clone();
    let bytes = tokio::task::spawn_blocking(move || read_all(stream.input)).await??;
    let (container, body) =
        sniff(&bytes).ok_or("the stream is in a container canon doesn't recognise")?;
    let path = out.with_extension(container);
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    write_atomically(&path, body)?;

    let mut report = json!({
        "service": format!("{service:?}").to_lowercase(),
        "id": id,
        "path": path,
        "bytes": body.len(),
        "container": container,
        "codec": format!("{:?}", info.codec).to_lowercase(),
        "sample_rate": info.sample_rate,
        "bit_depth": info.bit_depth,
        "channels": info.channels,
        "served_quality": served,
    });
    if let Some(track) = track {
        let meta = track.meta();
        report["title"] = json!(meta.title);
        report["artists"] = json!(meta.artists);
        report["album"] = json!(meta.album);
        report["release_date"] = json!(track.album.as_ref().and_then(|a| a.release_date.clone()));
        report["duration_ms"] = json!(meta.duration_ms);
        report["isrc"] = json!(track.isrc);
        report["artwork_url"] = json!(meta.artwork_url);
    }
    println!("{report}");
    Ok(())
}

type Opened = (ResolvedStream, Option<String>, Option<SourceTrack>);

async fn open_tidal(state_dir: &Path, id: &str, quality: Quality) -> Result<Opened, BoxError> {
    let connector = crate::tidal_connector(state_dir).await?;
    let session = crate::signed_in(&connector, Capability::Stream)?;
    // What quality Tidal actually serves is only in the resolve reply; the stream drops it.
    let served = session.resolve_stream(id, quality).await?.served_quality;
    let stream = session
        .clone()
        .open_stream_at(id, quality, Duration::ZERO)
        .await?;
    // Metadata is a catalog call, which a stream-only login may not grant: the audio is what
    // was asked for, so a missing description is a warning, not a failure.
    let describer = connector
        .session_for(Capability::Catalog)
        .unwrap_or(&session);
    let track = match describer.describe(id).await {
        Ok(track) => Some(track),
        Err(e) => {
            eprintln!("warning: no metadata for tidal track {id}: {e}");
            None
        }
    };
    Ok((stream, served, track))
}

async fn open_spotify(state_dir: &Path, id: &str) -> Result<Opened, BoxError> {
    let dir = state_dir.join("spotify.librespot");
    let spotify = canon_librespot::SpotifyAudio::restore(&dir)
        .await?
        .ok_or("not signed in to Spotify audio: run `canon spotify-play <id>` once to sign in")?;
    let stream = spotify.open_track(id).await?;
    Ok((stream, None, None))
}

fn read_all(mut input: Box<dyn canon_core::MediaInput>) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    input.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The container `bytes` are in, as a file extension, and where the container starts. A
/// decrypted Spotify file carries a header of its own before the first Ogg page, which the file
/// must not keep, so an Ogg stream is found by its first `OggS` within the first kilobyte.
fn sniff(bytes: &[u8]) -> Option<(&'static str, &[u8])> {
    if bytes.starts_with(b"fLaC") {
        return Some(("flac", bytes));
    }
    if bytes.get(4..8) == Some(b"ftyp") || bytes.get(4..8) == Some(b"styp") {
        return Some(("m4a", bytes));
    }
    if bytes.starts_with(b"ID3") || bytes.first() == Some(&0xff) {
        return Some(("mp3", bytes));
    }
    let head = &bytes[..bytes.len().min(1024)];
    let ogg = head.windows(4).position(|w| w == b"OggS")?;
    Some(("ogg", &bytes[ogg..]))
}

/// Write through a temporary sibling and rename, so an interrupted fetch never leaves a
/// truncated file that looks complete.
fn write_atomically(path: &Path, body: &[u8]) -> std::io::Result<()> {
    let mut tmp = PathBuf::from(path);
    tmp.as_mut_os_string().push(".part");
    let mut file = std::fs::File::create(&tmp)?;
    file.write_all(body)?;
    file.sync_all()?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::sniff;

    #[test]
    fn sniff_names_the_container_from_the_bytes() {
        assert_eq!(sniff(b"fLaC\0\0\0\x22").map(|s| s.0), Some("flac"));
        assert_eq!(sniff(b"\0\0\0\x18ftypiso6").map(|s| s.0), Some("m4a"));
        assert_eq!(sniff(b"ID3\x04").map(|s| s.0), Some("mp3"));
        assert_eq!(sniff(b"what is this"), None);
    }

    #[test]
    fn an_ogg_stream_loses_whatever_precedes_its_first_page() {
        let mut bytes = vec![0xa7; 167];
        bytes.extend_from_slice(b"OggS\0\x02rest");
        let (container, body) = sniff(&bytes).unwrap();
        assert_eq!(container, "ogg");
        assert!(body.starts_with(b"OggS"));
    }
}
