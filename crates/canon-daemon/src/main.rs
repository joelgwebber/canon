//! canon-daemon — the headless binary (`canon`).
//!
//! Two entry points over one wiring:
//! * `canon` / `canon serve` — run the daemon: spawn the player state core, restore the
//!   service connections from disk, and serve the WebSocket+JSON control plane so UIs and
//!   agents can drive playback and sign services in.
//! * `canon login <service>` — sign in at the terminal and make the first authenticated call.
//!
//! Both go through [`tidal_connector`], so credentials minted by `login` are exactly what
//! `serve` picks up.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

mod art;
mod audio;
mod autoplay;
mod control;
mod controller;
mod fetch;
#[cfg(any(target_os = "linux", test))]
mod firewall;
#[cfg(target_os = "macos")]
mod macos;
mod play_file;
mod player;
mod players;
mod remote;
mod settings;

use canon_api::{AppState, serve};
use canon_core::{Capability, Connector, LoginStatus, PlayerId, Quality, Sources};
use canon_tidal::{TidalConnector, WreqHttp};
use clap::{Parser, Subcommand};

pub(crate) type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// canon — a headless music daemon.
#[derive(Debug, Parser)]
#[command(name = "canon", version, about)]
struct Cli {
    /// Directory for tokens and other daemon state. Defaults to the platform data dir
    /// (override also via `CANON_STATE_DIR`). Settings live in the platform config dir
    /// (`settings.yaml`), or here when this is given, so a daemon given its own state dir has its
    /// own settings too.
    #[arg(long, global = true, env = "CANON_STATE_DIR")]
    state_dir: Option<PathBuf>,

    /// The port speakers reach canon on: its stream server listens here (TCP), and its DLNA
    /// searches go out from here (UDP), so one firewall rule admits both (docs/firewall.md).
    /// 0 picks a free port each time, which no firewall rule can name.
    #[arg(long, global = true, env = "CANON_LAN_PORT", default_value_t = canon_sink::DEFAULT_LAN_PORT)]
    lan_port: u16,

    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Debug, Subcommand)]
enum Cmd {
    /// Run the daemon and serve the control plane (the default).
    Serve {
        /// Address for the WebSocket+JSON control plane.
        #[arg(long, default_value = "127.0.0.1:7345")]
        bind: String,
    },
    /// Log a music service in via the OAuth device-code flow, then verify with an
    /// authenticated call.
    Login {
        /// Which service to log in (currently only `tidal`).
        #[arg(value_enum, default_value_t = LoginService::Tidal)]
        service: LoginService,
        /// Use the PKCE (browser-redirect) flow instead of device-code. Required for
        /// playback: Tidal no longer lets device-code tokens stream.
        #[arg(long)]
        pkce: bool,
        /// Step 2 of the PKCE flow: the URL you were redirected to after logging in
        /// (contains `?code=`). Omit to run step 1, which prints the login URL.
        #[arg(long, requires = "pkce")]
        redirect: Option<String>,
    },
    /// The interactive terminal client: now playing, the queue, transport.
    Tui {
        /// Address of the running daemon's control plane.
        #[arg(long, default_value = "127.0.0.1:7345")]
        connect: String,
        /// Which of the daemon's players to drive: each has its own queue and playback. The
        /// daemon's default player when omitted.
        #[arg(long)]
        player: Option<String>,
        /// A paired player's token (`canon pair <player>` on the server), which a server reachable
        /// from the network requires. It names the player, so `--player` may be left out.
        #[arg(long, env = "CANON_TOKEN", hide_env_values = true)]
        token: Option<String>,
        /// Drive it headlessly: toque's line protocol on stdin (`key space`, `type abc`,
        /// `wait 2000`, `snapshot`, `resize 100 30`, `quit`), a text frame per action on stdout.
        #[arg(long)]
        headless: bool,
        /// Terminal size for --headless, as WxH.
        #[arg(long, default_value = "100x30")]
        size: String,
        /// With --headless, print only the lines that changed after the first frame.
        #[arg(long)]
        diff: bool,
    },
    /// A player (canon-1ad8): carry out a player's playback against a remote `canon serve`, on
    /// this machine's output or the speakers on its LAN, with the TUI to control it. The server
    /// keeps the queue and the service logins; this plays. `--headless` runs without the TUI,
    /// reconnecting whenever the server goes (canon-7196).
    Player {
        /// Address of the server's control plane.
        #[arg(long, default_value = "127.0.0.1:7345")]
        connect: String,
        /// Which of the server's players this is. The server's default player when omitted (or
        /// the token's player).
        #[arg(long)]
        player: Option<String>,
        /// This player's token (`canon pair <player>` on the server), which a server reachable
        /// from the network requires.
        #[arg(long, env = "CANON_TOKEN", hide_env_values = true)]
        token: Option<String>,
        /// No TUI: just play, for a box with no screen. Reconnects when the server goes away.
        #[arg(long)]
        headless: bool,
        /// Drive the TUI from toque's line protocol on stdin, a text frame per action, at this
        /// size (`100x30`): how a player with a UI is checked from a script.
        #[arg(long, conflicts_with = "headless", hide = true)]
        script: Option<String>,
    },
    /// Pair a player with this server (canon-65d2): print a token it connects with
    /// (`--token`, or `CANON_TOKEN`). The token is that player's identity; pairing a player again
    /// replaces its token. Run on the server's machine: it writes to the server's state directory,
    /// and takes effect at once.
    Pair {
        /// The player to pair: 1 to 64 letters, digits, '.', '_' or '-'.
        player: Option<String>,
        /// List the paired players instead.
        #[arg(long, conflicts_with = "revoke")]
        list: bool,
        /// Unpair the player: its token stops working.
        #[arg(long)]
        revoke: bool,
    },
    /// Line-oriented client over a running `canon serve`: one command per line on stdin,
    /// so it drives equally well from a terminal or a pipe.
    ///
    /// `printf 'sink Tunes\nenqueue 520285418\nsleep 40\n' | canon control`
    Control {
        /// Track ids to enqueue on connect.
        track_ids: Vec<String>,
        /// Address of the running daemon's control plane.
        #[arg(long, default_value = "127.0.0.1:7345")]
        connect: String,
        /// Which of the daemon's players to drive: each has its own queue and playback. The
        /// daemon's default player when omitted.
        #[arg(long)]
        player: Option<String>,
        /// A paired player's token (`canon pair <player>` on the server), which a server reachable
        /// from the network requires. It names the player, so `--player` may be left out.
        #[arg(long, env = "CANON_TOKEN", hide_env_values = true)]
        token: Option<String>,
        /// Print every server frame as one line of JSON instead of a readable summary.
        #[arg(long)]
        json: bool,
        /// Print state transitions only, suppressing the once-a-second position echo.
        #[arg(long)]
        quiet: bool,
    },
    /// Resolve a Tidal track's stream (diagnostic): print manifest type, codec, and the
    /// resolved segment URLs.
    Resolve {
        /// Tidal track id.
        track_id: String,
        /// Requested quality (clamped to what the account/client can serve).
        #[arg(long, value_enum, default_value_t = QualityArg::Lossless)]
        quality: QualityArg,
    },
    /// Play a Spotify track through librespot and canon's engine on the local output (spike,
    /// yak canon-52fb). Signs in in a browser the first time (Premium only); later runs reuse the
    /// cached credentials in `<state_dir>/spotify.librespot/`.
    SpotifyPlay {
        /// The Spotify track id (base62, as in open.spotify.com/track/<id>).
        track: String,
        /// Stop after this many seconds (default: play to the end).
        #[arg(long)]
        secs: Option<u64>,
        /// Close the session before opening the track, as Spotify does now and then, so the open
        /// has to sign in again (canon-e828).
        #[arg(long)]
        drop_session: bool,
    },
    /// Save a track's stream, unchanged, to a local file, and print one JSON line describing it
    /// (canon-92d1). The extension is replaced by the one the bytes call for (`.flac`, `.m4a`,
    /// `.ogg`). Find Tidal ids with `canon tidal-get /v1/search/tracks query=...`.
    Fetch {
        /// The service the id belongs to.
        #[arg(value_enum)]
        service: fetch::FetchService,
        /// The track id: Tidal's number, or Spotify's base62 id.
        id: String,
        /// Where to write the file; its extension is chosen from the stream.
        #[arg(long)]
        out: PathBuf,
        /// Requested Tidal quality (clamped to what the account/client can serve).
        #[arg(long, value_enum, default_value_t = QualityArg::Lossless)]
        quality: QualityArg,
    },
    /// An authenticated GET of any Tidal API path, printed as JSON (diagnostic): for reading an
    /// endpoint's real shape before modelling it. The country code is added for you.
    TidalGet {
        /// The API path, e.g. `/v1/tracks/33348478`.
        path: String,
        /// Extra query parameters as `key=value`.
        query: Vec<String>,
    },
    /// Play a local audio file on the default output device, through the player actor and the
    /// engine the daemon uses, printing the actor's snapshots. Proves the decode -> ring -> cpal
    /// path end to end (canon-8629/canon-940d) and local-output position (canon-5ce4), with no
    /// daemon and no state directory.
    PlayFile {
        /// Path to a FLAC/AAC/MP4 file.
        path: PathBuf,
        /// Queue the file this many times, so tracks hand off gaplessly.
        #[arg(long, default_value_t = 1)]
        times: usize,
        /// Read commands from stdin, one per line: `sleep <secs>`, `seek <secs>|+N|-N`, `pause`,
        /// `play`, `vol <percent>`, `next`, `reopen`, `quit`.
        #[arg(long)]
        script: bool,
    },
    /// Browse the LAN for network renderers (Chromecast now, DLNA later) and print what the
    /// discovery supervisor finds. The first on-metal check that a real device is seen.
    Devices {
        /// How long to browse before printing, in seconds.
        #[arg(long, default_value_t = 4)]
        secs: u64,
    },
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum QualityArg {
    Low,
    High,
    Lossless,
    Hires,
}

impl From<QualityArg> for Quality {
    fn from(q: QualityArg) -> Self {
        match q {
            QualityArg::Low => Quality::Low,
            QualityArg::High => Quality::High,
            QualityArg::Lossless => Quality::Lossless,
            QualityArg::Hires => Quality::HiRes,
        }
    }
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum LoginService {
    Tidal,
}

#[tokio::main]
async fn main() -> Result<(), BoxError> {
    // reqwest's rustls feature and librespot's oauth2 dependency (a different reqwest major)
    // each pull in a different crypto provider (aws-lc-rs and ring); with both linked, rustls
    // can't pick a default automatically and panics on the first TLS handshake (canon-7531).
    // Install the one reqwest itself prefers, before any networking code can race it.
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("no CryptoProvider installed yet, this being the first line of main");

    let cli = Cli::parse();
    let settings_path = settings::path(cli.state_dir.as_deref(), &resolve_state_dir(None));
    let state_dir = resolve_state_dir(cli.state_dir.clone());
    // A command that draws a full-screen TUI owns the terminal: its logs go to a file in the
    // state dir instead, or every line would land on top of the screen (canon-394c).
    let owns_terminal = matches!(
        &cli.command,
        Some(Cmd::Tui {
            headless: false,
            ..
        }) | Some(Cmd::Player {
            headless: false,
            script: None,
            ..
        })
    );
    init_tracing(owns_terminal.then(|| state_dir.join("logs")));

    match cli.command.unwrap_or(Cmd::Serve {
        bind: "127.0.0.1:7345".to_string(),
    }) {
        Cmd::Serve { bind } => run_serve(&state_dir, &settings_path, &bind, cli.lan_port).await,
        Cmd::Login {
            service: LoginService::Tidal,
            pkce,
            redirect,
        } => {
            if pkce {
                run_login_pkce(&state_dir, redirect).await
            } else {
                run_login(&state_dir).await
            }
        }
        Cmd::Tui {
            connect,
            player,
            token,
            headless,
            size,
            diff,
        } => {
            let endpoint = endpoint(connect, player.as_deref(), token)?;
            if headless {
                let (width, height) = size
                    .split_once('x')
                    .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
                    .ok_or_else(|| format!("--size wants WxH, like 100x30, not {size}"))?;
                let runtime = tokio::runtime::Handle::current();
                tokio::task::spawn_blocking(move || {
                    canon_tui::run_headless(
                        runtime,
                        &endpoint,
                        toque::DriverOpts {
                            width,
                            height,
                            diff,
                        },
                    )
                })
                .await??;
            } else {
                canon_tui::run(&endpoint).await?;
            }
            Ok(())
        }
        Cmd::Control {
            track_ids,
            connect,
            player,
            token,
            json,
            quiet,
        } => {
            let endpoint = endpoint(connect, player.as_deref(), token)?;
            control::run(&endpoint, track_ids, json, quiet).await
        }
        Cmd::Resolve { track_id, quality } => {
            run_resolve(&state_dir, &track_id, quality.into()).await
        }
        Cmd::TidalGet { path, query } => run_tidal_get(&state_dir, &path, &query).await,
        Cmd::Fetch {
            service,
            id,
            out,
            quality,
        } => fetch::run(&state_dir, service, &id, &out, quality.into()).await,
        Cmd::PlayFile {
            path,
            times,
            script,
        } => play_file::run(path, times, script).await,
        Cmd::SpotifyPlay {
            track,
            secs,
            drop_session,
        } => run_spotify_play(&state_dir, &track, secs, drop_session).await,
        Cmd::Devices { secs } => run_devices(secs, cli.lan_port).await,
        Cmd::Player {
            connect,
            player,
            token,
            headless,
            script,
        } => {
            let endpoint = endpoint(connect, player.as_deref(), token)?;
            let script = script
                .map(|size| {
                    size.split_once('x')
                        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
                        .map(|(width, height)| toque::DriverOpts {
                            width,
                            height,
                            diff: false,
                        })
                        .ok_or_else(|| format!("--script wants WxH, like 100x30, not {size}"))
                })
                .transpose()?;
            player::run(endpoint, headless, script, cli.lan_port).await
        }
        Cmd::Pair {
            player,
            list,
            revoke,
        } => run_pair(&state_dir, player.as_deref(), list, revoke),
    }
}

/// Browse the LAN for renderers and print the discovery supervisor's snapshot. This is the
/// diagnostic that answers "does canon see my speaker?" before any casting is attempted.
async fn run_devices(secs: u64, lan_port: u16) -> Result<(), BoxError> {
    let discovery = canon_sink::DiscoveryService::spawn(lan_port)
        .map_err(|e| format!("start discovery: {e}"))?;
    println!("browsing for renderers for {secs}s …");
    tokio::time::sleep(std::time::Duration::from_secs(secs)).await;

    let devices = discovery.devices().borrow().clone();
    if devices.is_empty() {
        println!("no renderers found. check that the device is on and on this LAN subnet.");
    } else {
        println!("found {} renderer(s):", devices.len());
        for device in &devices {
            println!(
                "  {:<11} {:<24} {}  [{}]",
                format!("{:?}", device.kind),
                device.name,
                device.addr,
                device.id.0
            );
            if let Some(location) = &device.location {
                println!("  {:<11} described at {location}", "");
            }
        }
    }
    Ok(())
}

/// Open a Spotify track through librespot and play it locally, quietly, the way the daemon would:
/// canon's engine decodes it, nothing of librespot's playback is used.
async fn run_spotify_play(
    state_dir: &std::path::Path,
    track: &str,
    secs: Option<u64>,
    drop_session: bool,
) -> Result<(), BoxError> {
    use canon_core::EngineEvent;
    use canon_librespot::SpotifyAudio;

    let dir = state_dir.join("spotify.librespot");
    let spotify = match SpotifyAudio::restore(&dir).await? {
        Some(spotify) => spotify,
        None => {
            println!("signing in to Spotify in your browser …");
            SpotifyAudio::login(&dir).await?
        }
    };
    println!("signed in as {}", spotify.username());
    if drop_session {
        spotify.close_session().await;
        println!("closed the session");
    }

    let opened = std::time::Instant::now();
    let stream = spotify.open_track(track).await?;
    println!(
        "opened {track} as {:?} in {:.1}s",
        stream.info.codec,
        opened.elapsed().as_secs_f64()
    );
    let hint = stream.info.codec.extension_hint().map(str::to_owned);
    let (events_tx, mut events) = tokio::sync::mpsc::unbounded_channel();
    let audio = canon_audio::AudioPlayer::start(
        stream.input,
        hint,
        events_tx,
        stream.start_ms,
        stream.seek_to,
        canon_audio::Output::Local,
    );
    audio.set_volume(0.2);
    let deadline = secs.map(|s| tokio::time::Instant::now() + Duration::from_secs(s));
    loop {
        let event = match deadline {
            Some(at) => match tokio::time::timeout_at(at, events.recv()).await {
                Ok(event) => event,
                Err(_) => {
                    println!("stopping after {}s.", secs.unwrap_or(0));
                    break;
                }
            },
            None => events.recv().await,
        };
        match event {
            Some(EngineEvent::Loaded { sample_rate, .. }) => println!("output at {sample_rate} Hz"),
            Some(EngineEvent::Ended) | None => {
                println!("done.");
                break;
            }
            Some(EngineEvent::Failed(message)) => return Err(message.into()),
            Some(_) => {}
        }
    }
    audio.stop();
    Ok(())
}

/// Resolve a track's stream and print what came back — a diagnostic for the Tidal
/// stream-resolution path (playbackinfo -> manifest -> segment URLs).
async fn run_tidal_get(
    state_dir: &std::path::Path,
    path: &str,
    query: &[String],
) -> Result<(), BoxError> {
    let connector = tidal_connector(state_dir).await?;
    let session = signed_in(&connector, Capability::Catalog)?;
    let query: Vec<(&str, &str)> = query
        .iter()
        .map(|pair| pair.split_once('=').ok_or("query parameters are key=value"))
        .collect::<Result<_, _>>()?;
    let reply = session.get_json(path, &query).await?;
    println!("{}", serde_json::to_string_pretty(&reply)?);
    Ok(())
}

async fn run_resolve(
    state_dir: &std::path::Path,
    track_id: &str,
    quality: Quality,
) -> Result<(), BoxError> {
    let connector = tidal_connector(state_dir).await?;
    let session = signed_in(&connector, Capability::Stream)?;
    let resolved = session.resolve_stream(track_id, quality).await?;
    println!("resolved track {track_id}:");
    println!("  codec:          {:?}", resolved.codec);
    println!("  served quality: {:?}", resolved.served_quality);
    println!(
        "  sample rate:    {} Hz, bit depth: {:?}",
        resolved.info.sample_rate, resolved.info.bit_depth
    );
    println!("  extension hint: {}", resolved.extension_hint);
    println!(
        "  segments:       {} media (+{} init)",
        resolved.media_urls.len(),
        resolved.init_url.is_some() as u8
    );
    let total: f64 = resolved.segment_secs.iter().sum();
    if total > 0.0 {
        println!("  timeline:       {total:.1}s across the segment timeline");
    }
    if let Some(first) = resolved.init_url.as_ref().or(resolved.media_urls.first()) {
        let host = first.split('/').nth(2).unwrap_or("?");
        println!("  first segment:  {host}");
    }
    Ok(())
}

/// Run the player + control plane until a shutdown signal arrives.
async fn run_serve(
    state_dir: &std::path::Path,
    settings_path: &std::path::Path,
    bind: &str,
    lan_port: u16,
) -> Result<(), BoxError> {
    tracing::info!("canon daemon starting");
    #[cfg(target_os = "macos")]
    tokio::task::spawn_blocking(macos::check_firewall);
    #[cfg(target_os = "linux")]
    {
        let network = canon_sink::usable_interfaces(&canon_sink::host_interfaces())
            .into_iter()
            .map(|iface| iface.ip)
            .find(std::net::IpAddr::is_ipv4)
            .and_then(canon_sink::lan_network);
        firewall::check(lan_port, network.as_deref(), firewall::Port::Speakers);
    }

    // Restore the service connections. Each login method keeps its own credentials, and what a
    // connection grants decides what it is used for.
    let tidal = tidal_connector(state_dir).await?;
    for capability in [Capability::Stream, Capability::Catalog] {
        if tidal.grants(capability) {
            tracing::info!("tidal can {capability}");
        } else {
            tracing::info!("tidal can't {capability}: {}", tidal.hint(capability));
        }
    }

    // Confirm with Tidal that the streaming login really streams, off the startup path: a login
    // Tidal has stopped letting play is then routed around, and says so, before anyone presses
    // play.
    tokio::spawn({
        let tidal = Arc::clone(&tidal);
        async move { tidal.probe().await }
    });

    // The user's settings. A file that doesn't parse stops the daemon here, saying where it is;
    // a missing one is written out, with every setting in it to edit.
    let settings = Arc::new(
        settings::FileSettings::load(settings_path, &state_dir.join("settings.json")).await?,
    );
    tracing::info!("settings: {}", settings_path.display());
    let settings_store: Arc<dyn canon_core::SettingsStore> = settings.clone();

    // Spotify's Web API login: library and browsing, no audio. Its client id is the user's own
    // app's, read from settings at each sign-in, so setting it needs no restart.
    let spotify = canon_spotify::SpotifyConnector::restore(
        Arc::new(canon_spotify::ReqwestHttp::new()?),
        state_dir,
        settings_store.clone(),
    )
    .await?;

    // Where tracks come from, shared by playback and by the library, which describes new ones.
    // Tidal first, so it stays the service browsed when a client doesn't name one.
    // Which service a track plays from follows the user's order (streaming.order), read at each
    // use.
    // Spotify's audio: a second Spotify connector, librespot's (Premium; unofficial). Its cached
    // login is resumed here, which connects to Spotify, so a missing network costs a warning,
    // not the daemon.
    let librespot =
        canon_librespot::LibrespotConnector::restore(&state_dir.join("spotify.librespot")).await;

    let sources = Sources::new()
        .with_connector(tidal)
        .with_connector(Arc::new(spotify))
        .with_connector(Arc::new(librespot))
        .with_preference(settings_store.clone());

    // The library: every track a client names becomes (or already is) one of its entities.
    let library_path = state_dir.join("library.sqlite");
    let library = canon_library::Library::open(&library_path)
        .await
        .map_err(|e| format!("open the library at {}: {e}", library_path.display()))?;

    // Who the library's tracks and albums are, according to MusicBrainz: their MBIDs, and every
    // ISRC each recording is released under, so a track can be matched onto a service that
    // lists it under another. In the background, at MusicBrainz's pace, while
    // `library.identify` is on.
    tokio::spawn(
        canon_musicbrainz::Identifier::new(
            library.clone(),
            Arc::new(canon_musicbrainz::MusicBrainz::new()?),
        )
        .run(settings_store.clone()),
    );

    // LAN renderer discovery, so clients can list and select network sinks. A discovery failure
    // is not fatal: local playback must still work (and on macOS discovery needs a permission
    // grant the daemon can't obtain for itself).
    let discovery = match canon_sink::DiscoveryService::spawn(lan_port) {
        Ok(discovery) => {
            tracing::info!("renderer discovery started");
            Some(Arc::new(discovery))
        }
        Err(e) => {
            tracing::warn!("renderer discovery unavailable: {e}");
            None
        }
    };

    // Every player the server keeps (canon-973d): each its own actor, controller and autoplay,
    // made when a connection first names it (`/ws?player=<id>`; `default` otherwise), with the
    // queue it had before a restart.
    // Signs the audio URLs players fetch from (canon-65d2); its key is kept in the state dir.
    let signer = canon_api::StreamSigner::in_dir(state_dir)?;
    let players = Arc::new(players::PlayerRegistry::new(players::Shared {
        sources: sources.clone(),
        quality: Quality::Lossless,
        settings: settings_store,
        discovery,
        streams: Arc::new(controller::StreamHost::new(lan_port)),
        library: library.clone(),
        signer: Some(signer.clone()),
    }));
    let listener = tokio::net::TcpListener::bind(bind).await?;
    let addr = listener.local_addr()?;
    tracing::info!(%addr, "control plane listening (ws /ws)");
    // Bound to loopback, the server trusts this machine, as it always has: whoever can reach it can
    // read its state directory anyway. Reachable from the network, it admits paired players only
    // (canon-65d2), and its port must get through the firewall like the LAN port's.
    let access = if addr.ip().is_loopback() {
        canon_api::Access::Open
    } else {
        tracing::info!("not on loopback: only paired players may connect (canon pair <player>)");
        #[cfg(target_os = "linux")]
        firewall::check(addr.port(), None, firewall::Port::Players);
        canon_api::Access::Paired
    };

    let state = Arc::new(
        AppState::new(players.clone())
            .with_access(access, canon_api::TokenStore::in_dir(state_dir))
            .with_settings(settings)
            .with_audio(
                Arc::new(audio::ServerAudio::new(
                    library.clone(),
                    sources.clone(),
                    Quality::HiRes,
                )),
                signer,
            )
            .with_art(Arc::new(art::ServerArt::new(
                library.clone(),
                Box::new(art::HttpFetch::new()?),
                state_dir.join("art"),
            )))
            .with_library(library, sources),
    );

    tokio::select! {
        result = serve(state, listener) => {
            result?;
        }
        () = shutdown_signal() => {
            tracing::info!("shutdown signal received; stopping");
        }
    }

    players.shut_down().await;
    Ok(())
}

/// Drive the device-code login to completion at the terminal, then prove it with an
/// authenticated call.
async fn run_login(state_dir: &std::path::Path) -> Result<(), BoxError> {
    let connector = tidal_connector(state_dir).await?;
    let session = connector.session(canon_tidal::connector::DEVICE)?;

    let code = session.begin_login().await?;
    println!("\nTo authorize canon with Tidal:");
    if let Some(complete) = &code.verification_uri_complete {
        println!("  open {complete}");
    }
    println!(
        "  or visit https://{} and enter code: {}\n",
        code.verification_uri.trim_start_matches("https://"),
        code.user_code
    );
    println!(
        "Waiting for approval (this code expires in {}s)…",
        code.expires_in
    );

    let deadline = tokio::time::Instant::now() + Duration::from_secs(code.expires_in);
    let mut interval = code.interval.max(1);
    loop {
        if tokio::time::Instant::now() >= deadline {
            return Err("device code expired before approval".into());
        }
        tokio::time::sleep(Duration::from_secs(interval)).await;
        match session.poll_login().await? {
            LoginStatus::Pending => {}
            LoginStatus::SlowDown => interval += 2,
            LoginStatus::Authorized => break,
        }
    }

    let account = session.account().await?;
    let country = account
        .attributes
        .get("country_code")
        .map(String::as_str)
        .unwrap_or("?");
    println!(
        "\nLogged in to Tidal as user {} (country {}). Tokens saved.",
        account.user_id, country
    );
    Ok(())
}

/// Drive the PKCE (browser-redirect) login: print the login URL, read the pasted
/// redirect URL, exchange it, and verify with an authenticated call. This is the
/// streaming-capable path.
async fn run_login_pkce(
    state_dir: &std::path::Path,
    redirect: Option<String>,
) -> Result<(), BoxError> {
    let connector = tidal_connector(state_dir).await?;
    let session = connector.session(canon_tidal::connector::PKCE)?;

    let Some(redirect) = redirect else {
        // Step 1: print the login URL and park the challenge for step 2.
        let url = session.pkce_login_url().await?;
        println!(
            "\nTo authorize canon with Tidal (streaming):\n\
             \n  1. Open this URL in a browser and log in:\n\n     {url}\n\
             \n  2. You'll land on a blank or \"Oops\" page. Copy that page's URL from the\n\
             \x20    address bar (it contains ...?code=...) and run:\n\
             \n     canon login tidal --pkce --redirect '<that URL>'\n"
        );
        return Ok(());
    };

    // Step 2: complete the exchange and verify with an authenticated call.
    session.complete_pkce_login(&redirect).await?;
    let account = session.account().await?;
    let country = account
        .attributes
        .get("country_code")
        .map(String::as_str)
        .unwrap_or("?");
    println!(
        "\nLogged in to Tidal (PKCE) as user {} (country {}). Streaming tokens saved.",
        account.user_id, country
    );
    Ok(())
}

/// Tidal's connector over the browser-impersonation HTTP client, restoring each login method's
/// credentials from the state directory.
async fn tidal_connector(state_dir: &std::path::Path) -> Result<Arc<TidalConnector>, BoxError> {
    let http = Arc::new(WreqHttp::chrome_android()?);
    Ok(Arc::new(TidalConnector::restore(http, state_dir).await?))
}

/// The signed-in Tidal session for `need`, or what to do about there being none.
fn signed_in(
    connector: &TidalConnector,
    need: Capability,
) -> Result<Arc<canon_tidal::TidalSession>, BoxError> {
    connector
        .session_for(need)
        .cloned()
        .ok_or_else(|| format!("Tidal can't {need}: {}", connector.hint(need)).into())
}

/// Resolve the state directory: an explicit flag/env wins, else the platform data dir,
/// else a `.canon` fallback in the current directory.
fn resolve_state_dir(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = explicit {
        return dir;
    }
    if let Some(dirs) = directories::ProjectDirs::from("", "", "canon") {
        return dirs.data_dir().to_path_buf();
    }
    PathBuf::from(".canon")
}

/// Log to stderr, or, when `to_dir` is given, to `<to_dir>/canon.log` (appended; the terminal
/// then belongs to a TUI). Never stdout: that is a client's output (`control --json`, a scripted
/// TUI's frames), and log lines mixed into it corrupt it.
fn init_tracing(to_dir: Option<PathBuf>) {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        // Quiet Symphonia's benign per-open chatter (the "skipped 4 bytes of junk" probe note on
        // every fMP4 open, and the isomp4 demuxer INFO lines).
        tracing_subscriber::EnvFilter::new(
            "info,symphonia_core::formats::probe=error,symphonia_format_isomp4=warn",
        )
    });
    let file = to_dir.and_then(|dir| {
        std::fs::create_dir_all(&dir).ok()?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("canon.log"))
            .ok()
    });
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    match file {
        Some(file) => builder
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(file))
            .init(),
        // No terminal to protect, or no file to be had: stderr.
        None => builder.with_writer(std::io::stderr).init(),
    }
}

/// Where a client connects, from its flags.
fn endpoint(
    addr: String,
    player: Option<&str>,
    token: Option<String>,
) -> Result<canon_tui::Endpoint, BoxError> {
    Ok(canon_tui::Endpoint {
        addr,
        player: player.map(PlayerId::parse).transpose()?,
        token,
    })
}

/// `canon pair`: pair, list or unpair players.
fn run_pair(
    state_dir: &std::path::Path,
    player: Option<&str>,
    list: bool,
    revoke: bool,
) -> Result<(), BoxError> {
    let tokens = canon_api::TokenStore::in_dir(state_dir);
    if list {
        for paired in tokens.list()? {
            println!("{}", paired.player);
        }
        return Ok(());
    }
    let player = PlayerId::parse(player.ok_or("name the player to pair: canon pair <player>")?)?;
    if revoke {
        if tokens.revoke(&player)? {
            println!("unpaired {player}: its token no longer works");
        } else {
            println!("{player} wasn't paired");
        }
        return Ok(());
    }
    let token = tokens.pair(&player)?;
    eprintln!("paired {player}. Its token, shown once (pairing again replaces it):");
    println!("{token}");
    Ok(())
}

/// Resolve when the process is asked to stop (Ctrl-C, or SIGTERM on unix).
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
}
