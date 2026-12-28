//! A controllable, streaming, self-healing audio player (yaks canon-940d + canon-a7d6).
//!
//! [`AudioPlayer::start`] kicks off decode → ring → cpal on a background thread and
//! returns immediately; pause/resume/stop and volume take effect live. Progress is
//! reported as [`EngineEvent`]s so the player state actor stays authoritative.
//!
//! ## Robustness (canon-940d)
//! Output runs as a sequence of *device sessions*. If the device fails — unplugged,
//! sleep/wake, a CoreAudio error — cpal's error callback flips a flag; the engine tears
//! the stream down, reopens the device (preferring the same one by name, else the
//! current default), and continues, emitting [`EngineEvent::DeviceChanged`] so position
//! stays continuous (the tide-2f85 contract, honoured in types). The decoder keeps its
//! place across a reopen, so playback resumes rather than restarts.
//!
//! When the device can't serve the source sample rate, the engine resamples
//! ([`crate::resample`]) instead of erroring, so a 44.1 kHz track still plays on a
//! 48 kHz-only device.
//!
//! ## Gapless hand-off (canon-1838)
//!
//! A playback can be given its successor while it plays ([`AudioPlayer::prepare_next`]). At the
//! end of the current track the feed loop carries straight on into it — same device session, same
//! ring, no drain and no reopen — provided it has the same format (a format change is a break:
//! the track ends and the next one starts as usual). The engine then watches for the listener to
//! actually reach the join: the last samples of the old track are still in the ring when the new
//! one starts decoding. When the clock passes the boundary, the engine moves the clock onto the
//! new track and reports [`EngineEvent::Advanced`].
//!
//! ## Position (canon-5ce4)
//!
//! Local-output position is the frames the realtime callback emitted, counted in the engine's
//! own [`FrameClock`]. Nothing outside the engine reads it: a [`Reporter`] thread turns it into
//! [`EngineEvent::LocalPosition`] every [`LocalClock::REPORT_EVERY`], whether or not it moved,
//! so a stalled output reads as reports that stop moving. The callback only bumps an atomic;
//! the reporter, off the realtime thread, does the sending. The same thread watches for a
//! gapless crossing, so `Advanced` and the reports either side of it go out in order: no report
//! from the old track can arrive after the player has moved on to the new one.
//!
//! Testability note: a real unplug / sleep can't be triggered from a test harness, so
//! [`AudioPlayer::request_reopen`] forces the same reopen path (reacquiring the current
//! device) to exercise the recovery mechanism end to end.

use std::io::{Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use canon_core::{EngineEvent, LocalClock, MediaInput, PcmSink, PositionDrive};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use tokio::sync::mpsc::UnboundedSender;

use crate::clock::{FrameClock, frames_at};
use crate::error::PlayError;
use crate::remix::remix;
use crate::resample::LinearResampler;

/// Ring depth in milliseconds of audio.
const RING_MILLIS: u32 = 500;
/// Let the device play out its buffer this long after the ring drains at end of track.
const DRAIN_TAIL: Duration = Duration::from_millis(250);
/// How long to keep retrying to (re)open a device before giving up.
const REOPEN_ATTEMPTS: u32 = 40;
/// Pause between failed (re)open attempts (~40 × 250ms ≈ 10s of grace for sleep/wake).
const REOPEN_BACKOFF: Duration = Duration::from_millis(250);
/// How far ahead of realtime the network output path is allowed to run. A renderer reads ahead
/// as far as we let it, so this is the buffer it has against a hiccup on the network: at 2s, a
/// KEF on Wi-Fi ran dry every ten minutes or so with our feed perfectly on time, lost a second
/// or two of playback each time, and once gave up on the stream mid-track (canon-9c73). The
/// producer must still not race arbitrarily far ahead of the consumer, which would overrun the
/// stream server's ring; its capacity is sized to hold this lead with room to spare.
/// It is also why frames fed are not playback position on this path — see [`PositionDrive`].
const NETWORK_LEAD: Duration = Duration::from_secs(10);

/// Where a playback sends its audio.
///
/// The output is chosen per playback at [`AudioPlayer::start`]. Switching sinks is a restart on
/// the new output at the current position (v1 has a single active output), so the engine never
/// re-routes a live stream mid-flight.
pub enum Output {
    /// The local default device (cpal), with device-loss / sleep-wake recovery.
    Local,
    /// A network renderer's PCM sink — e.g. the FLAC encoder tap feeding a Cast stream. The
    /// engine feeds it decoded PCM paced to realtime; position is the renderer's to report.
    /// `joins`: whether following tracks may be joined on to this stream (flow mode).
    Network { sink: Box<dyn PcmSink>, joins: bool },
}

/// Live, lock-free control shared with the decode thread and the realtime callback.
struct Controls {
    paused: AtomicBool,
    stopped: AtomicBool,
    /// Set by the cpal error callback (or [`AudioPlayer::request_reopen`]) to trigger a
    /// device reopen.
    device_failed: AtomicBool,
    volume: AtomicU32,
    muted: AtomicBool,
}

impl Controls {
    fn new() -> Self {
        Self {
            paused: AtomicBool::new(false),
            stopped: AtomicBool::new(false),
            device_failed: AtomicBool::new(false),
            volume: AtomicU32::new(1.0f32.to_bits()),
            muted: AtomicBool::new(false),
        }
    }
    fn gain(&self) -> f32 {
        if self.muted.load(Ordering::Relaxed) {
            0.0
        } else {
            f32::from_bits(self.volume.load(Ordering::Relaxed))
        }
    }
}

/// The next track, decoded far enough to know its format, waiting to be joined on.
struct Prepared {
    decode: Decode,
    /// The playback generation it becomes when the listener reaches it.
    to: u64,
}

/// Where a successor waits for the feed loop. Filled from a helper thread, taken at end of track.
type NextSlot = Arc<Mutex<Option<Prepared>>>;

/// A running playback. Dropping it stops playback; prefer explicit [`stop`](Self::stop).
pub struct AudioPlayer {
    controls: Arc<Controls>,
    next: NextSlot,
    /// The last successor [`cancel_next`](Self::cancel_next) gave up on, so one still being
    /// opened is dropped instead of filling the slot afterwards.
    cancelled: Arc<AtomicU64>,
}

impl AudioPlayer {
    /// Play `input` on `output`, reporting progress on `events`. On the local output that
    /// includes its position ([`EngineEvent::LocalPosition`]), which is the only way it leaves
    /// the engine.
    pub fn start(
        input: Box<dyn MediaInput>,
        extension_hint: Option<String>,
        events: UnboundedSender<EngineEvent>,
        start_ms: u64,
        seek: Option<Duration>,
        output: Output,
    ) -> AudioPlayer {
        let controls = Arc::new(Controls::new());
        let next: NextSlot = Arc::new(Mutex::new(None));
        let thread_controls = Arc::clone(&controls);
        let thread_next = Arc::clone(&next);
        std::thread::Builder::new()
            .name("canon-audio".into())
            .spawn(move || {
                let hint = extension_hint.as_deref();
                let result = match output {
                    Output::Local => run(
                        input,
                        hint,
                        &thread_controls,
                        &events,
                        start_ms,
                        seek,
                        &thread_next,
                    ),
                    Output::Network { sink, joins } => run_network(
                        input,
                        hint,
                        &thread_controls,
                        &events,
                        start_ms,
                        seek,
                        sink,
                        joins,
                        &thread_next,
                    ),
                };
                if let Err(e) = result
                    && !thread_controls.stopped.load(Ordering::Relaxed)
                {
                    let _ = events.send(EngineEvent::Failed(e.to_string()));
                }
            })
            .expect("spawn audio thread");
        AudioPlayer {
            controls,
            next,
            cancelled: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Give this playback its successor, to be joined on without a break at the end of the
    /// current track. It becomes playback `to` when the listener reaches it.
    ///
    /// The decoder is opened here, on its own thread: probing a stream means fetching its first
    /// bytes, and that must never happen on the feed path, whose ring holds half a second. If it
    /// is not ready by the end of the track, or turns out to be a different format, the track just
    /// ends and the successor is started as usual. On a network output it is joined on to the same
    /// stream (flow mode): the renderer never sees the boundary.
    pub fn prepare_next(
        &self,
        input: Box<dyn MediaInput>,
        extension_hint: Option<String>,
        to: u64,
    ) {
        let slot = Arc::clone(&self.next);
        let cancelled = Arc::clone(&self.cancelled);
        let spawned = std::thread::Builder::new()
            .name("canon-audio-next".into())
            .spawn(
                move || match Decode::open(input, extension_hint.as_deref(), None) {
                    Ok(decode) => {
                        let mut slot = slot.lock().expect("next slot poisoned");
                        if cancelled.load(Ordering::Acquire) != to {
                            *slot = Some(Prepared { decode, to });
                        }
                    }
                    Err(e) => tracing::warn!("next track not prepared for a gapless join: {e}"),
                },
            );
        if let Err(e) = spawned {
            tracing::warn!("next track not prepared for a gapless join: {e}");
        }
    }

    /// Give up on successor `to`: the queue no longer has it next. Too late if it has already
    /// been joined on; the player handles that when it hears the join.
    pub fn cancel_next(&self, to: u64) {
        self.cancelled.store(to, Ordering::Release);
        let mut slot = self.next.lock().expect("next slot poisoned");
        if slot.as_ref().is_some_and(|prepared| prepared.to == to) {
            *slot = None;
        }
    }

    pub fn pause(&self) {
        self.controls.paused.store(true, Ordering::Relaxed);
    }
    pub fn resume(&self) {
        self.controls.paused.store(false, Ordering::Relaxed);
    }
    pub fn stop(&self) {
        self.controls.stopped.store(true, Ordering::Relaxed);
    }
    pub fn set_volume(&self, volume: f32) {
        self.controls
            .volume
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }
    pub fn set_muted(&self, muted: bool) {
        self.controls.muted.store(muted, Ordering::Relaxed);
    }
    /// Force a device reopen. Diagnostic hook to exercise recovery without a real device
    /// change (see the module note).
    pub fn request_reopen(&self) {
        self.controls.device_failed.store(true, Ordering::Relaxed);
    }
}

impl Drop for AudioPlayer {
    fn drop(&mut self) {
        self.controls.stopped.store(true, Ordering::Relaxed);
    }
}

/// A [`MediaInput`] presented to Symphonia: as a forward, non-seekable stream (a network
/// stream, whose seeks are really re-fetches), unless the source said its bytes can be sought
/// and asked to start mid-track, when the demuxer may seek it (with its length measured up
/// front, which a demuxer bisecting the file needs).
struct ForwardSource {
    inner: Box<dyn MediaInput>,
    byte_len: Option<u64>,
}

impl ForwardSource {
    fn new(mut inner: Box<dyn MediaInput>, seekable: bool) -> Self {
        let byte_len = if seekable {
            let at = inner.stream_position().ok();
            let len = inner.seek(SeekFrom::End(0)).ok();
            match (at, len) {
                (Some(at), Some(len)) if inner.seek(SeekFrom::Start(at)).is_ok() => Some(len),
                _ => None,
            }
        } else {
            None
        };
        Self { inner, byte_len }
    }
}
impl Read for ForwardSource {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.inner.read(buf)
    }
}
impl Seek for ForwardSource {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.inner.seek(pos)
    }
}
impl symphonia::core::io::MediaSource for ForwardSource {
    fn is_seekable(&self) -> bool {
        self.byte_len.is_some()
    }
    fn byte_len(&self) -> Option<u64> {
        self.byte_len
    }
}

/// The decode half: owns the demuxer/decoder and yields interleaved source-rate chunks.
pub(crate) struct Decode {
    format: Box<dyn symphonia::core::formats::FormatReader>,
    decoder: Box<dyn symphonia::core::codecs::audio::AudioDecoder>,
    track_id: u32,
    first: Option<Vec<f32>>,
    pub(crate) source_rate: u32,
    pub(crate) channels: u16,
    /// The bit depth the codec says the samples have, where it says (FLAC, ALAC; not the lossy
    /// codecs, which decode to floats).
    pub(crate) bits_per_sample: Option<u32>,
    /// Where decoding really starts, in track time, when the input was sought into.
    pub(crate) started_at_ms: Option<u64>,
}

impl Decode {
    /// Open `input` for decoding; with `seek`, decode from that point of a seekable input (the
    /// demuxer lands on the packet at or before it, and `started_at_ms` says where).
    pub(crate) fn open(
        input: Box<dyn MediaInput>,
        extension_hint: Option<&str>,
        seek: Option<Duration>,
    ) -> Result<Decode, PlayError> {
        use symphonia::core::codecs::audio::AudioDecoderOptions;
        use symphonia::core::formats::probe::Hint;
        use symphonia::core::formats::{FormatOptions, TrackType};
        use symphonia::core::io::MediaSourceStream;
        use symphonia::core::meta::MetadataOptions;

        // A source that offers a seek says its bytes can be sought, from the very start too: a
        // plain MP4 has its index at the end, and playing it from 0 needs the demuxer to get there.
        let seekable = seek.is_some();
        let seek = seek.filter(|at| !at.is_zero());
        let mss = MediaSourceStream::new(
            Box::new(ForwardSource::new(input, seekable)),
            Default::default(),
        );
        let mut hint = Hint::new();
        if let Some(ext) = extension_hint {
            hint.with_extension(ext);
        }
        let mut format = symphonia::default::get_probe()
            .probe(
                &hint,
                mss,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(|e| PlayError::Decode(format!("probe: {e}")))?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| PlayError::Decode("no audio track".into()))?;
        let track_id = track.id;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or_else(|| PlayError::Decode("no codec params".into()))?
            .clone();
        let time_base = track.time_base;
        let bits_per_sample = params.bits_per_sample;
        let mut decoder = symphonia::default::get_codecs()
            .make_audio_decoder(&params, &AudioDecoderOptions::default())
            .map_err(|e| PlayError::Decode(format!("no decoder: {e}")))?;

        let started_at_ms = match seek {
            Some(at) => {
                use symphonia::core::formats::{SeekMode, SeekTo};
                let time = symphonia::core::units::Time::try_from_secs_f64(at.as_secs_f64())
                    .ok_or_else(|| PlayError::Decode(format!("can't seek to {at:?}")))?;
                let seeked = format
                    .seek(
                        SeekMode::Accurate,
                        SeekTo::Time {
                            time,
                            track_id: Some(track_id),
                        },
                    )
                    .map_err(|e| PlayError::Decode(format!("seek: {e}")))?;
                decoder.reset();
                let landed = time_base
                    .and_then(|base| base.calc_time(seeked.actual_ts))
                    .map_or(at.as_secs_f64(), |time| time.as_secs_f64());
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                Some((landed.max(0.0) * 1000.0) as u64)
            }
            None => None,
        };

        let mut first = Vec::new();
        let (source_rate, channels) = loop {
            let packet = match format.next_packet() {
                Ok(Some(p)) => p,
                Ok(None) => return Err(PlayError::Decode("stream had no audio".into())),
                Err(e) => return Err(PlayError::Decode(format!("demux: {e}"))),
            };
            if packet.track_id != track_id {
                continue;
            }
            match decoder.decode(&packet) {
                Ok(decoded) => {
                    let rate = decoded.spec().rate();
                    let ch = decoded.spec().channels().count() as u16;
                    decoded.copy_to_vec_interleaved(&mut first);
                    break (rate, ch);
                }
                Err(symphonia::core::errors::Error::DecodeError(_)) => continue,
                Err(e) => return Err(PlayError::Decode(format!("decode: {e}"))),
            }
        };
        if source_rate == 0 || channels == 0 {
            return Err(PlayError::Decode("stream reported no rate/channels".into()));
        }
        Ok(Decode {
            format,
            decoder,
            track_id,
            first: Some(first),
            source_rate,
            channels,
            bits_per_sample,
            started_at_ms,
        })
    }

    /// The next interleaved source-rate chunk, or `None` at end of stream.
    pub(crate) fn next(&mut self) -> Result<Option<Vec<f32>>, PlayError> {
        if let Some(first) = self.first.take() {
            return Ok(Some(first));
        }
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(p)) => p,
                Ok(None) => return Ok(None),
                Err(symphonia::core::errors::Error::ResetRequired) => return Ok(None),
                Err(e) => return Err(PlayError::Decode(format!("demux: {e}"))),
            };
            if packet.track_id != self.track_id {
                continue;
            }
            match self.decoder.decode(&packet) {
                Ok(decoded) => {
                    let mut buf = Vec::new();
                    decoded.copy_to_vec_interleaved(&mut buf);
                    return Ok(Some(buf));
                }
                Err(symphonia::core::errors::Error::DecodeError(_))
                | Err(symphonia::core::errors::Error::IoError(_)) => continue,
                Err(e) => return Err(PlayError::Decode(format!("decode: {e}"))),
            }
        }
    }
}

/// A join the listener has not reached yet: where the old track ends on the clock, and the
/// playback that follows it.
#[derive(Clone, Copy)]
struct Crossing {
    boundary: u64,
    to: u64,
}

/// How often the reporter looks for the listener reaching a join. Finer than the position
/// reports, so a title changes within a few tens of milliseconds of the music doing so.
const CROSSING_POLL: Duration = Duration::from_millis(20);

/// Everything that turns the local output's frame count into engine events: the count, a join
/// not yet heard, and the channel to the player. Every event about position goes out under the
/// one lock, so a report and an `Advanced` can never pass each other: the player reads each
/// report against the track it was taken on.
struct Tracker {
    clock: Arc<FrameClock>,
    crossing: Mutex<Option<Crossing>>,
    events: UnboundedSender<EngineEvent>,
}

impl Tracker {
    fn new(clock: Arc<FrameClock>, events: UnboundedSender<EngineEvent>) -> Self {
        Self {
            clock,
            crossing: Mutex::new(None),
            events,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Crossing>> {
        self.crossing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The feed loop has joined the next track on: the listener reaches it at `crossing`.
    fn join(&self, crossing: Crossing) {
        *self.lock() = Some(crossing);
    }

    /// Whether a join is still waiting for the listener to reach it.
    fn joining(&self) -> bool {
        self.lock().is_some()
    }

    /// Once the listener has reached the join (or, with `force`, regardless — the ring drained
    /// past it), move the clock onto the new track, say so, and report where it now stands.
    fn cross_if_reached(&self, force: bool) {
        let mut crossing = self.lock();
        if let Some(Crossing { boundary, to }) = *crossing
            && (force || self.clock.frames() >= boundary)
        {
            self.clock.rebase(boundary);
            let _ = self.events.send(EngineEvent::Advanced { to });
            let _ = self
                .events
                .send(EngineEvent::LocalPosition(self.clock.position()));
            *crossing = None;
        }
    }

    /// Report the position the emitted frames add up to, moved or not.
    fn report(&self) {
        let _crossing = self.lock();
        let _ = self
            .events
            .send(EngineEvent::LocalPosition(self.clock.position()));
    }
}

/// The thread that reports local-output position: off the realtime thread, which only bumps
/// the frame count, and off the feed thread, which can block for seconds on a slow source while
/// the ring keeps the device playing. Stopped and joined on drop.
struct Reporter {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Reporter {
    fn spawn(tracker: Arc<Tracker>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let thread = std::thread::Builder::new()
            .name("canon-position".into())
            .spawn(move || {
                let mut next_report = Instant::now();
                while !thread_stop.load(Ordering::Relaxed) {
                    tracker.cross_if_reached(false);
                    let now = Instant::now();
                    if now >= next_report {
                        tracker.report();
                        // Fixed cadence from the first report, without catching up on missed
                        // ones: a late report is still the truth, and a burst says nothing more.
                        next_report += LocalClock::REPORT_EVERY;
                        if next_report < now {
                            next_report = now + LocalClock::REPORT_EVERY;
                        }
                    }
                    std::thread::sleep(CROSSING_POLL);
                }
            });
        match thread {
            Ok(thread) => Self {
                stop,
                thread: Some(thread),
            },
            Err(e) => {
                tracing::warn!("no position reports for this playback: {e}");
                Self { stop, thread: None }
            }
        }
    }
}

impl Drop for Reporter {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The prepared successor, if it is ready and can be joined on: the same source format, so the
/// same device session and resampler carry straight on.
fn take_joinable(next: &NextSlot, source_rate: u32, channels: u16) -> Option<Prepared> {
    let prepared = next.lock().expect("next slot poisoned").take()?;
    if prepared.decode.source_rate == source_rate && prepared.decode.channels == channels {
        Some(prepared)
    } else {
        tracing::debug!(
            "next track is {} Hz × {}, not {source_rate} Hz × {channels}: a break, not a join",
            prepared.decode.source_rate,
            prepared.decode.channels
        );
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn run(
    input: Box<dyn MediaInput>,
    extension_hint: Option<&str>,
    controls: &Arc<Controls>,
    events: &UnboundedSender<EngineEvent>,
    start_ms: u64,
    seek: Option<Duration>,
    next: &NextSlot,
) -> Result<(), PlayError> {
    let mut decode = Decode::open(input, extension_hint, seek)?;
    let start_ms = decode.started_at_ms.unwrap_or(start_ms);
    let source_rate = decode.source_rate;
    let channels = decode.channels;

    let clock = Arc::new(FrameClock::new());
    let tracker = Arc::new(Tracker::new(Arc::clone(&clock), events.clone()));
    // Started with the first device session, once the clock has a rate; lives across reopens
    // (whose stall it reports) and stops when this returns.
    let mut reporter: Option<Reporter> = None;
    let mut preferred_name: Option<String> = None;
    // Frames of the current track fed to the device, on the clock's scale: where on the clock the
    // track will have ended once everything fed so far has been heard.
    let mut fed: u64 = 0;

    // Device-session loop: each iteration opens a device and plays until it ends, is
    // stopped, or the device fails (then we reopen).
    loop {
        if controls.stopped.load(Ordering::Relaxed) {
            return Ok(());
        }
        controls.device_failed.store(false, Ordering::Relaxed);

        let session = open_session(
            preferred_name.as_deref(),
            source_rate,
            channels,
            &clock,
            controls,
        )?;
        preferred_name = Some(session.device_name.clone());
        let mut producer = session.producer;
        let device_rate = session.device_rate;
        let _stream = session.stream; // kept alive for the session
        // The device decides how many channels it takes (canon-6ae5); frames are remixed to that
        // before they are resampled, so the resampler and the ring work in device channels.
        let device_channels = session.device_channels;
        if device_channels != channels {
            tracing::info!(
                device = %session.device_name,
                source_channels = channels,
                device_channels,
                "the device takes a different channel count than the track has; remixing"
            );
        }
        let mut resampler = (device_rate != source_rate)
            .then(|| LinearResampler::new(source_rate, device_rate, device_channels));

        if reporter.is_none() {
            // Position = frames/device_rate is real elapsed time whether or not we resample.
            // (The callback may already have emitted a few frames; they count from here.)
            let start = Duration::from_millis(start_ms);
            clock.reset(device_rate, start);
            fed = frames_at(start, device_rate);
            // `Loaded` first: the player opens its position clock on it, and reads every report
            // after it against that.
            let _ = events.send(EngineEvent::Loaded {
                sample_rate: device_rate,
                duration_ms: None,
                start_ms,
                drive: PositionDrive::Frames,
                joins: true,
            });
            reporter = Some(Reporter::spawn(Arc::clone(&tracker)));
        } else {
            let _ = events.send(EngineEvent::DeviceChanged);
        }

        let mut ended = false;
        'feed: loop {
            if controls.stopped.load(Ordering::Relaxed) {
                return Ok(());
            }
            if controls.device_failed.load(Ordering::Relaxed) {
                break 'feed; // reopen
            }
            let source = match decode.next()? {
                Some(chunk) => chunk,
                // End of this track. Carry straight on into its successor if there is one we can
                // join — one join in flight at a time, so a track shorter than the ring ends
                // normally rather than stacking joins the clock hasn't reached.
                None => match (!tracker.joining())
                    .then(|| take_joinable(next, source_rate, channels))
                    .flatten()
                {
                    Some(prepared) => {
                        tracker.join(Crossing {
                            boundary: fed,
                            to: prepared.to,
                        });
                        decode = prepared.decode;
                        fed = 0; // counted from the join, which the clock is rebased onto
                        continue 'feed;
                    }
                    None => {
                        ended = true;
                        break 'feed;
                    }
                },
            };
            let source = if device_channels == channels {
                source
            } else {
                remix(&source, channels, device_channels)
            };
            let samples = match resampler.as_mut() {
                Some(r) => r.process(&source),
                None => source,
            };
            if !push_all(&mut producer, &samples, controls) {
                if controls.stopped.load(Ordering::Relaxed) {
                    return Ok(());
                }
                break 'feed; // device failed mid-push -> reopen
            }
            fed += (samples.len() / usize::from(device_channels)) as u64;
        }

        if ended {
            // Wait for the ring to drain (respecting stop / a late device failure).
            let ring_capacity = producer.buffer().capacity();
            while producer.slots() < ring_capacity {
                if controls.stopped.load(Ordering::Relaxed) {
                    return Ok(());
                }
                if controls.device_failed.load(Ordering::Relaxed) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            std::thread::sleep(DRAIN_TAIL);
            if !controls.stopped.load(Ordering::Relaxed)
                && !controls.device_failed.load(Ordering::Relaxed)
            {
                // Nothing about position may follow the end.
                drop(reporter.take());
                // A join the ring drained past without the reporter catching it (a very short
                // final track): the listener has heard it, so report it before the end.
                tracker.cross_if_reached(true);
                tracker.report();
                let _ = events.send(EngineEvent::Ended);
                return Ok(());
            }
            // A device failure during drain: fall through to reopen and finish there.
        }
        // Drop `_stream` at end of scope, then loop to reopen.
    }
}

/// Network output: decode → submit PCM to a [`PcmSink`] (the FLAC encoder tap), paced to
/// wall-clock realtime and kept ~[`NETWORK_LEAD`] ahead so the renderer's buffer stays fed
/// without the producer racing far past the consumer.
///
/// Frames fed to the encoder measure how far ahead of realtime this loop runs, not where the
/// listener is, so this path reports no position of its own (no [`EngineEvent::LocalPosition`]).
/// The renderer reports that, and the player reconciles to it (`PositionDrive::Renderer`).
///
/// Volume/mute are *not* applied here: a network renderer controls its own volume (see the sink's
/// `set_volume`), so scaling the PCM would double it. End-of-stream does **not** emit
/// [`EngineEvent::Ended`] — the renderer is still playing out its buffer after we stop feeding, so
/// completion is reported by the sink's own status feedback (Cast MEDIA_STATUS), not by frames
/// fed. Returning drops `sink`, whose `Drop` flushes its trailing frame.
///
/// In flow mode a prepared successor of the same format is joined on at end of track, into the
/// same sink — one stream, no boundary the renderer can see. The join is reported with its time on
/// the stream ([`EngineEvent::Joined`]); when the listener actually reaches it is the renderer's to
/// say, through its position reports.
#[allow(clippy::too_many_arguments)]
fn run_network(
    input: Box<dyn MediaInput>,
    extension_hint: Option<&str>,
    controls: &Arc<Controls>,
    events: &UnboundedSender<EngineEvent>,
    start_ms: u64,
    seek: Option<Duration>,
    mut sink: Box<dyn PcmSink>,
    joins: bool,
    next: &NextSlot,
) -> Result<(), PlayError> {
    let mut decode = Decode::open(input, extension_hint, seek)?;
    let start_ms = decode.started_at_ms.unwrap_or(start_ms);
    let source_rate = decode.source_rate;
    let channels = decode.channels;

    // Position on this path comes from the renderer, not from us: see `PositionDrive::Renderer`.
    let _ = events.send(EngineEvent::Loaded {
        sample_rate: source_rate,
        duration_ms: None,
        start_ms,
        drive: PositionDrive::Renderer,
        joins,
    });

    let mut play_start = Instant::now();
    let mut frames_fed: u64 = 0;

    loop {
        if controls.stopped.load(Ordering::Relaxed) {
            return Ok(());
        }
        if controls.paused.load(Ordering::Relaxed) {
            let paused_at = Instant::now();
            while controls.paused.load(Ordering::Relaxed)
                && !controls.stopped.load(Ordering::Relaxed)
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            // Paused time must not count against pacing, or we'd sprint to catch up on resume.
            play_start += paused_at.elapsed();
            continue;
        }

        let asked = Instant::now();
        let next_chunk = decode.next()?;
        let waited = asked.elapsed();
        if waited > Duration::from_millis(250) {
            let fed_secs = frames_fed as f64 / f64::from(source_rate);
            let lead = fed_secs - play_start.elapsed().as_secs_f64();
            tracing::warn!(
                waited_ms = waited.as_millis() as u64,
                fed_secs,
                lead_secs = lead,
                "network feed: stalled waiting on the source"
            );
        }
        let chunk = match next_chunk {
            Some(chunk) => chunk,
            None => match joins
                .then(|| take_joinable(next, source_rate, channels))
                .flatten()
            {
                // Flow: carry straight on into the successor, on the same stream.
                Some(prepared) => {
                    let at = Duration::from_secs_f64(frames_fed as f64 / f64::from(source_rate));
                    let _ = events.send(EngineEvent::Joined {
                        to: prepared.to,
                        at,
                    });
                    decode = prepared.decode;
                    continue;
                }
                // Exhausted; Ended arrives via the sink's status feedback.
                None => {
                    tracing::debug!(
                        fed_secs = frames_fed as f64 / f64::from(source_rate),
                        "network feed: source exhausted"
                    );
                    return Ok(());
                }
            },
        };
        let frames = (chunk.len() / channels as usize) as u64;
        sink.submit(&chunk, source_rate, channels);
        // Frames fed, not frames heard — the renderer is ~NETWORK_LEAD plus its own buffer
        // behind this point.
        frames_fed += frames;

        // Stay ~NETWORK_LEAD ahead of realtime; sleep off any excess.
        let target =
            play_start + Duration::from_secs_f64(frames_fed as f64 / f64::from(source_rate));
        if let Some(ahead) = target.checked_duration_since(Instant::now())
            && ahead > NETWORK_LEAD
        {
            pace_sleep(ahead - NETWORK_LEAD, controls);
        }
    }
}

/// Sleep `dur`, waking promptly on stop/pause so control latency stays low even mid-pace.
fn pace_sleep(dur: Duration, controls: &Arc<Controls>) {
    let end = Instant::now() + dur;
    loop {
        if controls.stopped.load(Ordering::Relaxed) || controls.paused.load(Ordering::Relaxed) {
            return;
        }
        let now = Instant::now();
        if now >= end {
            return;
        }
        std::thread::sleep((end - now).min(Duration::from_millis(20)));
    }
}

/// A live output session: the device, its stream, the ring producer, and the rate.
struct Session {
    stream: cpal::Stream,
    producer: rtrb::Producer<f32>,
    device_rate: u32,
    /// How many channels the device takes: the source's when it has them, else whatever it has.
    device_channels: u16,
    device_name: String,
}

/// Open (or reopen) a device session, retrying with backoff so a brief disappearance
/// (sleep/wake) heals rather than fails.
fn open_session(
    preferred_name: Option<&str>,
    source_rate: u32,
    channels: u16,
    clock: &Arc<FrameClock>,
    controls: &Arc<Controls>,
) -> Result<Session, PlayError> {
    let mut last_err = PlayError::NoDevice;
    for attempt in 0..REOPEN_ATTEMPTS {
        if controls.stopped.load(Ordering::Relaxed) {
            return Err(PlayError::Device("stopped while opening device".into()));
        }
        match try_open_session(preferred_name, source_rate, channels, clock, controls) {
            Ok(session) => return Ok(session),
            Err(e) => {
                if attempt == 0 {
                    // Once, not per attempt: the retries are silent, so without this the log says
                    // nothing until they run out, and then only the last error.
                    tracing::warn!(error = %e, "the output device is not usable yet; retrying");
                }
                last_err = e;
                std::thread::sleep(REOPEN_BACKOFF);
            }
        }
    }
    Err(last_err)
}

fn try_open_session(
    preferred_name: Option<&str>,
    source_rate: u32,
    channels: u16,
    clock: &Arc<FrameClock>,
    controls: &Arc<Controls>,
) -> Result<Session, PlayError> {
    let (device, device_name) = resolve_device(preferred_name)?;
    let config = choose_config(&device, &device_name, source_rate, channels)?;
    let device_rate = config.sample_rate.0;
    // From here on `channels` is the device's: the ring, the callback and the frame clock all
    // count in what the device takes, and the engine remixes the track's frames to it.
    let device_channels = config.channels;

    let ring_capacity =
        ((device_rate as usize * usize::from(device_channels) * RING_MILLIS as usize) / 1000)
            .max(usize::from(device_channels));
    let (producer, mut consumer) = rtrb::RingBuffer::<f32>::new(ring_capacity);

    let cb_clock = Arc::clone(clock);
    let channels_usize = usize::from(device_channels);
    let cb_controls = Arc::clone(controls);
    let err_controls = Arc::clone(controls);
    let stream = device
        .build_output_stream(
            &config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                if cb_controls.paused.load(Ordering::Relaxed)
                    || cb_controls.stopped.load(Ordering::Relaxed)
                {
                    data.iter_mut().for_each(|s| *s = 0.0);
                    return;
                }
                let gain = cb_controls.gain();
                let mut filled = 0usize;
                for slot in data.iter_mut() {
                    match consumer.pop() {
                        Ok(sample) => {
                            *slot = sample * gain;
                            filled += 1;
                        }
                        Err(_) => *slot = 0.0,
                    }
                }
                cb_clock.advance((filled / channels_usize) as u64);
            },
            move |err| {
                eprintln!("[audio] output stream error: {err}");
                err_controls.device_failed.store(true, Ordering::Relaxed);
            },
            None,
        )
        .map_err(|e| PlayError::Device(format!("build stream: {e}")))?;
    stream
        .play()
        .map_err(|e| PlayError::Device(format!("play: {e}")))?;

    Ok(Session {
        stream,
        producer,
        device_rate,
        device_channels,
        device_name,
    })
}

/// Resolve the output device, preferring the same one by name (stable identity across a
/// disconnect/reconnect) and falling back to the current default.
fn resolve_device(preferred_name: Option<&str>) -> Result<(cpal::Device, String), PlayError> {
    let host = cpal::default_host();
    if let Some(name) = preferred_name
        && let Ok(devices) = host.output_devices()
    {
        for device in devices {
            if device.name().ok().as_deref() == Some(name) {
                return Ok((device, name.to_string()));
            }
        }
    }
    let device = host.default_output_device().ok_or(PlayError::NoDevice)?;
    let name = device.name().unwrap_or_else(|_| "default".to_string());
    Ok((device, name))
}

/// What a device says it can run: `f32` frames of `channels`, at any rate from `min_rate` to
/// `max_rate`. Only the `f32` offers are kept; the engine feeds nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Offer {
    channels: u16,
    min_rate: u32,
    max_rate: u32,
}

/// The format [`pick_config`] settles on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pick {
    channels: u16,
    rate: u32,
}

/// Choose how to open a device for a track of `source_channels` at `source_rate`, given what it
/// `offers` and its `default` format (`f32` channels and rate), or `None` when it has no `f32`
/// output at all.
///
/// The device is opened as it is, and the engine remixes and resamples the track to fit
/// (canon-6ae5): a track is mono and the speakers are stereo, a headset in call mode is mono and
/// the track is stereo, a display has eight channels. Refusing to play over a channel count
/// ended the track after ten seconds of retries.
///
/// *Channels:* the track's own count if the device offers it, else the device's default (the
/// format it is already running), else the nearest it offers: the fewest that still hold every
/// channel, or failing that the most it has.
/// *Rate:* the track's own if the device runs at it with those channels (bit-perfect), else the
/// device's default rate, else the highest the device offers.
fn pick_config(
    offers: &[Offer],
    default: Option<(u16, u32)>,
    source_rate: u32,
    source_channels: u16,
) -> Option<Pick> {
    let channels = if offers.iter().any(|o| o.channels == source_channels) {
        source_channels
    } else if let Some((channels, _)) = default {
        channels
    } else {
        let wanted = offers
            .iter()
            .map(|o| o.channels)
            .filter(|&c| c >= source_channels)
            .min();
        wanted.or_else(|| offers.iter().map(|o| o.channels).max())?
    };

    let ours = || offers.iter().filter(move |o| o.channels == channels);
    let rate = if ours().any(|o| o.min_rate <= source_rate && source_rate <= o.max_rate) {
        source_rate
    } else if let Some((c, rate)) = default
        && c == channels
    {
        rate
    } else {
        ours().next()?.max_rate
    };
    Some(Pick { channels, rate })
}

/// Choose an `f32` output config for the device: see [`pick_config`].
fn choose_config(
    device: &cpal::Device,
    device_name: &str,
    source_rate: u32,
    channels: u16,
) -> Result<cpal::StreamConfig, PlayError> {
    let offers: Vec<Offer> = device
        .supported_output_configs()
        .map_err(|e| PlayError::Device(format!("query configs: {e}")))?
        .filter(|r| r.sample_format() == cpal::SampleFormat::F32)
        .map(|r| Offer {
            channels: r.channels(),
            min_rate: r.min_sample_rate().0,
            max_rate: r.max_sample_rate().0,
        })
        .collect();
    let default_config = device.default_output_config();
    let default = default_config
        .as_ref()
        .ok()
        .filter(|d| d.sample_format() == cpal::SampleFormat::F32)
        .map(|d| (d.channels(), d.sample_rate().0));

    match pick_config(&offers, default, source_rate, channels) {
        Some(pick) => Ok(cpal::StreamConfig {
            channels: pick.channels,
            sample_rate: cpal::SampleRate(pick.rate),
            buffer_size: cpal::BufferSize::Default,
        }),
        // Name the device and what it said: this is the error that turns up in a log from a
        // laptop that was fine a minute ago, and "no config" alone doesn't say which device the
        // default had become.
        None => Err(PlayError::UnsupportedFormat(format!(
            "{device_name:?} offers no f32 output (f32 configs: {}; default format: {})",
            describe_offers(&offers),
            match &default_config {
                Ok(d) => format!(
                    "{} channels, {} Hz, {:?}",
                    d.channels(),
                    d.sample_rate().0,
                    d.sample_format()
                ),
                Err(e) => format!("unavailable: {e}"),
            },
        ))),
    }
}

fn describe_offers(offers: &[Offer]) -> String {
    if offers.is_empty() {
        return "none".into();
    }
    offers
        .iter()
        .map(|o| {
            format!(
                "{} channels at {}-{} Hz",
                o.channels, o.min_rate, o.max_rate
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Push all samples into the ring, parking on a full ring but bailing promptly on stop or
/// device failure. Returns `false` if interrupted.
fn push_all(producer: &mut rtrb::Producer<f32>, samples: &[f32], controls: &Arc<Controls>) -> bool {
    for &sample in samples {
        loop {
            if controls.stopped.load(Ordering::Relaxed)
                || controls.device_failed.load(Ordering::Relaxed)
            {
                return false;
            }
            match producer.push(sample) {
                Ok(()) => break,
                Err(rtrb::PushError::Full(_)) => std::thread::sleep(Duration::from_millis(2)),
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain_m4a() -> Box<dyn MediaInput> {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets/aac_plain.m4a");
        Box::new(std::fs::File::open(path).expect("asset"))
    }

    /// A seekable input asked to start mid-track decodes from there, and says where it landed:
    /// at or just before the time asked for (a packet boundary).
    #[test]
    fn a_seekable_input_starts_where_it_is_asked_to() {
        let decode = Decode::open(plain_m4a(), Some("m4a"), Some(Duration::from_millis(1_200)))
            .expect("opens");
        let landed = decode.started_at_ms.expect("sought");
        assert!((1_000..=1_200).contains(&landed), "landed at {landed} ms");
        // (Opened forward-only this asset can't be read at all: its index is at the end, the
        // canon-6a92 case, which a seekable input also fixes.)
    }

    /// A device that offers `channels` at the given rate ranges, and runs at `default`.
    fn offers(channels: u16, rates: &[(u32, u32)]) -> Vec<Offer> {
        rates
            .iter()
            .map(|&(min_rate, max_rate)| Offer {
                channels,
                min_rate,
                max_rate,
            })
            .collect()
    }

    /// The built-in speakers of the laptop this was found on: stereo, fixed rates, running at
    /// 44.1 kHz.
    fn speakers() -> Vec<Offer> {
        offers(2, &[(44_100, 44_100), (48_000, 48_000), (96_000, 96_000)])
    }

    #[test]
    fn a_track_the_device_runs_as_it_is_is_opened_as_it_is() {
        let pick = pick_config(&speakers(), Some((2, 44_100)), 96_000, 2);
        assert_eq!(
            pick,
            Some(Pick {
                channels: 2,
                rate: 96_000
            })
        );
    }

    #[test]
    fn a_rate_the_device_lacks_falls_back_to_the_rate_it_is_running() {
        let pick = pick_config(&speakers(), Some((2, 44_100)), 32_000, 2);
        assert_eq!(
            pick,
            Some(Pick {
                channels: 2,
                rate: 44_100
            })
        );
    }

    /// canon-6ae5: a mono track on stereo-only speakers was refused (after ten seconds of retries)
    /// for want of a one-channel config.
    #[test]
    fn a_mono_track_plays_on_stereo_speakers_at_its_own_rate() {
        let pick = pick_config(&speakers(), Some((2, 48_000)), 44_100, 1);
        assert_eq!(
            pick,
            Some(Pick {
                channels: 2,
                rate: 44_100
            })
        );
    }

    /// canon-6ae5: a headset in call mode is one channel at 16 kHz, and a stereo track was
    /// refused for want of two.
    #[test]
    fn a_stereo_track_plays_on_a_mono_headset_at_the_rate_it_runs() {
        let headset = offers(1, &[(16_000, 16_000)]);
        let pick = pick_config(&headset, Some((1, 16_000)), 44_100, 2);
        assert_eq!(
            pick,
            Some(Pick {
                channels: 1,
                rate: 16_000
            })
        );
    }

    #[test]
    fn a_stereo_track_plays_on_an_eight_channel_display() {
        let display = offers(8, &[(48_000, 48_000), (96_000, 96_000)]);
        let pick = pick_config(&display, Some((8, 48_000)), 44_100, 2);
        assert_eq!(
            pick,
            Some(Pick {
                channels: 8,
                rate: 48_000
            })
        );
    }

    /// An aggregate device that lists four channels but runs as a stereo pair: what it is running
    /// as wins over what it lists, as it always did.
    #[test]
    fn what_the_device_is_running_as_wins_over_a_wider_list() {
        let aggregate = offers(4, &[(44_100, 44_100), (48_000, 48_000)]);
        let pick = pick_config(&aggregate, Some((2, 44_100)), 44_100, 2);
        assert_eq!(
            pick,
            Some(Pick {
                channels: 2,
                rate: 44_100
            })
        );
    }

    #[test]
    fn without_a_default_the_nearest_channel_count_that_holds_the_track_is_taken() {
        let mut device = offers(1, &[(44_100, 44_100)]);
        device.extend(offers(6, &[(44_100, 44_100)]));
        device.extend(offers(4, &[(44_100, 44_100)]));
        let pick = pick_config(&device, None, 44_100, 2).expect("a pick");
        assert_eq!(pick.channels, 4);
        // Nothing holds three channels' worth: the widest there is.
        let narrow = {
            let mut d = offers(1, &[(44_100, 44_100)]);
            d.extend(offers(2, &[(44_100, 44_100)]));
            d
        };
        assert_eq!(
            pick_config(&narrow, None, 44_100, 6).map(|p| p.channels),
            Some(2)
        );
    }

    #[test]
    fn without_a_default_or_a_matching_rate_the_highest_rate_offered_is_taken() {
        let device = offers(2, &[(44_100, 48_000), (96_000, 192_000)]);
        let pick = pick_config(&device, None, 32_000, 2);
        assert_eq!(
            pick,
            Some(Pick {
                channels: 2,
                rate: 48_000
            })
        );
    }

    #[test]
    fn a_device_with_no_f32_output_gets_no_pick() {
        assert_eq!(pick_config(&[], None, 44_100, 2), None);
    }

    #[test]
    fn a_device_known_only_by_its_default_is_opened_at_that() {
        let pick = pick_config(&[], Some((2, 48_000)), 44_100, 2);
        assert_eq!(
            pick,
            Some(Pick {
                channels: 2,
                rate: 48_000
            })
        );
    }
}
