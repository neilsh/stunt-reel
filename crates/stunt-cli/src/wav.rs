//! 16-bit mono WAV bytes.

/// The 44-byte header of a WAV file of `samples` samples at `rate_hz`.
pub(crate) fn header(samples: u64, rate_hz: u32) -> Vec<u8> {
    let data_len = u32::try_from(samples.saturating_mul(2)).unwrap_or(u32::MAX - 36);
    let mut out = Vec::with_capacity(44);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&data_len.saturating_add(36).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate_hz.to_le_bytes());
    out.extend_from_slice(&(rate_hz * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // bytes a frame
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out
}

/// The bytes of `pcm`, -1 to 1, after a [`header`].
pub(crate) fn samples(pcm: &[f32]) -> Vec<u8> {
    let sample = |&sample: &f32| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "clamped to the i16 range first"
        )]
        let value = (sample * 32_768.0).round().clamp(-32_768.0, 32_767.0) as i16;
        value.to_le_bytes()
    };
    pcm.iter().flat_map(sample).collect()
}
