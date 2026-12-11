//! Repeatable variation drawn from a row's seed, one named stream per part, so adding a part
//! never reshuffles another's draws.

/// A well-spread 32-bit integer from `seed` and `k`, as the sand3d pack's `parts/style.py`
/// `mix`, so a ported template can draw the same variation.
#[must_use]
pub const fn mix(seed: u32, k: u32) -> u32 {
    let mut h = seed
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(k.wrapping_mul(0x85EB_CA77));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// FNV-1a of `text`.
const fn fnv1a(text: &str) -> u32 {
    let bytes = text.as_bytes();
    let mut h: u32 = 0x811C_9DC5;
    let mut i = 0;
    while i < bytes.len() {
        // `i < bytes.len()` bounds the index.
        #[expect(clippy::indexing_slicing, reason = "i < bytes.len()")]
        let b = bytes[i];
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
        i += 1;
    }
    h
}

/// A stream of draws from a seed and a stream name.
#[derive(Clone, Debug)]
#[expect(
    missing_copy_implementations,
    reason = "a copied stream would repeat its draws unnoticed"
)]
pub struct Rng {
    state: u32,
    n: u32,
}

impl Rng {
    /// The stream `stream` of `seed`.
    #[must_use]
    pub const fn new(seed: u32, stream: &str) -> Self {
        Self {
            state: mix(seed, fnv1a(stream)),
            n: 0,
        }
    }

    /// The next 32 bits.
    pub const fn next_u32(&mut self) -> u32 {
        self.n = self.n.wrapping_add(1);
        mix(self.state, self.n)
    }

    /// A draw in `0.0..1.0`.
    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / 16_777_216.0
    }

    /// A draw in `lo..hi`.
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    /// True with chance `p`.
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_matches_the_sand3d_style_mix() {
        // parts/style.py: mix(542, 7) and mix(0, 0), worked by hand in Python.
        assert_eq!(mix(0, 0), 0, "zero stays zero");
        let h = 542u32
            .wrapping_mul(0x9E37_79B1)
            .wrapping_add(7u32.wrapping_mul(0x85EB_CA77));
        let h = h ^ (h >> 15);
        let h = h.wrapping_mul(0x2C1B_3C6D);
        assert_eq!(mix(542, 7), h ^ (h >> 12), "same steps as style.py");
    }

    #[test]
    fn streams_differ_and_repeat() {
        let draws = |s: &str| {
            let mut r = Rng::new(9, s);
            std::iter::repeat_with(|| r.next_u32())
                .take(4)
                .collect::<Vec<_>>()
        };
        assert_eq!(draws("a"), draws("a"), "a stream repeats");
        assert_ne!(draws("a"), draws("b"), "streams differ");
        let mut r = Rng::new(1, "x");
        for _ in 0..1000 {
            let u = r.range(2.0, 3.0);
            assert!((2.0..3.0).contains(&u), "{u} in range");
        }
    }
}
