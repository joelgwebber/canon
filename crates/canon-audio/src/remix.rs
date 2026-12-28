//! Channel-count conversion for the local output (yak canon-6ae5).
//!
//! The device decides how many channels it takes, not the track. A Bluetooth headset in call mode
//! is mono; a monitor or a receiver over HDMI can be eight; the built-in speakers are stereo, and
//! plenty of tracks are mono. When the two differ the engine opens the device as it is and remixes
//! the decoded frames to it, rather than refusing to play.
//!
//! The rules are deliberately plain, since music is stereo almost without exception:
//!
//! * to mono: every channel averaged, so nothing clips and nothing is dropped;
//! * from mono: the one channel on the front left and right, silence elsewhere;
//! * otherwise (stereo into more channels, or more channels into fewer): channels keep their
//!   place, up to as many as both have, and any extra output channel is silent. A source with a
//!   layout beyond stereo loses its extra channels on a stereo device. Folding a 5.1 mix down
//!   properly needs to know what each channel is, which the decoder doesn't tell us.

/// Convert interleaved `f32` frames from `from` channels to `to`. Whole frames only: a trailing
/// partial frame is dropped. Either count being zero yields no samples.
pub fn remix(input: &[f32], from: u16, to: u16) -> Vec<f32> {
    let (from, to) = (usize::from(from), usize::from(to));
    if from == 0 || to == 0 {
        return Vec::new();
    }
    let frames = input.len() / from;
    let mut out = Vec::with_capacity(frames * to);
    for frame in input.chunks_exact(from) {
        if to == 1 {
            out.push(frame.iter().sum::<f32>() / from as f32);
        } else if from == 1 {
            out.extend_from_slice(&[frame[0], frame[0]]);
            out.resize(out.len() + (to - 2), 0.0);
        } else {
            let kept = from.min(to);
            out.extend_from_slice(&frame[..kept]);
            out.resize(out.len() + (to - kept), 0.0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_to_stereo_plays_the_same_in_both_ears() {
        assert_eq!(
            remix(&[0.1, 0.2, 0.3], 1, 2),
            [0.1, 0.1, 0.2, 0.2, 0.3, 0.3]
        );
    }

    #[test]
    fn stereo_to_mono_averages_the_channels() {
        assert_eq!(remix(&[1.0, 0.0, 0.5, 0.25], 2, 1), [0.5, 0.375]);
    }

    #[test]
    fn a_louder_than_full_scale_pair_cannot_clip_in_mono() {
        // The worst a stereo pair can do is both channels at full scale, which averages to the
        // same full scale rather than doubling it.
        assert_eq!(remix(&[1.0, 1.0, -1.0, -1.0], 2, 1), [1.0, -1.0]);
    }

    #[test]
    fn mono_into_many_channels_fills_the_front_pair_only() {
        assert_eq!(
            remix(&[0.5, -0.5], 1, 4),
            [0.5, 0.5, 0.0, 0.0, -0.5, -0.5, 0.0, 0.0]
        );
    }

    #[test]
    fn stereo_into_many_channels_keeps_the_pair_and_silences_the_rest() {
        assert_eq!(
            remix(&[0.1, 0.2, 0.3, 0.4], 2, 8),
            [
                0.1, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, //
                0.3, 0.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]
        );
    }

    #[test]
    fn more_channels_than_the_device_has_are_dropped_from_the_end() {
        assert_eq!(remix(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 6, 2), [1.0, 2.0]);
    }

    #[test]
    fn the_same_count_passes_through() {
        assert_eq!(remix(&[0.1, 0.2, 0.3, 0.4], 2, 2), [0.1, 0.2, 0.3, 0.4]);
    }

    #[test]
    fn a_trailing_partial_frame_is_dropped_and_zero_channels_yield_nothing() {
        assert_eq!(remix(&[0.1, 0.2, 0.3], 2, 1).len(), 1);
        assert!(remix(&[0.1, 0.2], 0, 2).is_empty());
        assert!(remix(&[0.1, 0.2], 2, 0).is_empty());
    }
}
