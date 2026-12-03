use std::time::Duration;

/// A tiny deterministic pseudo random number generator (xorshift64*).
///
/// The same seed always produces the same sequence, which makes every
/// behaviour that uses randomness reproducible in tests. It is not suitable
/// for anything security related.
///
/// # Examples
///
/// ```
/// use bineka::sim::Rng;
///
/// let mut a = Rng::new(42);
/// let mut b = Rng::new(42);
/// assert_eq!(a.next_u32(), b.next_u32()); // same seed, same numbers
///
/// let dice = a.below(6);
/// assert!(dice < 6);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

/// Used instead of a zero seed, because xorshift never leaves the zero state.
const FALLBACK_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

impl Rng {
    /// Creates a generator from a seed. Any value is fine, including zero.
    pub const fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { FALLBACK_SEED } else { seed },
        }
    }

    /// Returns the next 32 random bits.
    pub fn next_u32(&mut self) -> u32 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        (self.state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }

    /// Returns a number in `0..bound`.
    ///
    /// The tiny bias of the multiply-shift method (at most `bound / 2^32`) is
    /// irrelevant for the small bounds used here.
    ///
    /// # Panics
    ///
    /// Panics if `bound` is zero.
    pub fn below(&mut self, bound: u32) -> u32 {
        assert!(bound > 0, "bound must be greater than zero");
        ((u64::from(self.next_u32()) * u64::from(bound)) >> 32) as u32
    }

    /// Returns `true` or `false` with equal probability.
    pub fn coin_flip(&mut self) -> bool {
        self.next_u32() >> 31 == 1
    }

    /// Returns a duration between `min` and `max` (both inclusive of the
    /// range, evenly spread).
    ///
    /// # Panics
    ///
    /// Panics if `min` is greater than `max`.
    pub fn duration_between(&mut self, min: Duration, max: Duration) -> Duration {
        assert!(min <= max, "min must not be greater than max");
        let fraction = f64::from(self.next_u32()) / f64::from(u32::MAX);
        (min + (max - min).mul_f64(fraction)).min(max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // `proptest::prelude` also exports a `Rng`; use ours explicitly.
    use crate::sim::Rng;

    #[test]
    fn the_same_seed_gives_the_same_sequence() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        for _ in 0..100 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }

    #[test]
    fn different_seeds_give_different_sequences() {
        let a: Vec<u32> = (0..8)
            .map({
                let mut r = Rng::new(1);
                move |_| r.next_u32()
            })
            .collect();
        let b: Vec<u32> = (0..8)
            .map({
                let mut r = Rng::new(2);
                move |_| r.next_u32()
            })
            .collect();
        assert_ne!(a, b);
    }

    #[test]
    fn a_zero_seed_still_produces_varied_numbers() {
        let mut r = Rng::new(0);
        let first = r.next_u32();
        assert!((0..20).any(|_| r.next_u32() != first));
    }

    #[test]
    fn results_are_spread_evenly_over_the_buckets() {
        let mut r = Rng::new(12345);
        let mut counts = [0u32; 4];
        for _ in 0..20_000 {
            counts[r.below(4) as usize] += 1;
        }
        for count in counts {
            assert!(
                (4_500..5_500).contains(&count),
                "uneven buckets: {counts:?}"
            );
        }
    }

    #[test]
    fn coin_flips_are_roughly_fair() {
        let mut r = Rng::new(99);
        let heads = (0..10_000).filter(|_| r.coin_flip()).count();
        assert!((4_500..5_500).contains(&heads), "heads: {heads}");
    }

    #[test]
    #[should_panic(expected = "greater than zero")]
    fn below_zero_is_rejected() {
        let _ = Rng::new(1).below(0);
    }

    proptest! {
        #[test]
        fn below_stays_below_the_bound(seed in any::<u64>(), bound in 1u32..=u32::MAX) {
            let mut r = Rng::new(seed);
            for _ in 0..16 {
                prop_assert!(r.below(bound) < bound);
            }
        }

        #[test]
        fn durations_stay_within_their_range(
            seed in any::<u64>(), min_ms in 0u64..10_000, extra_ms in 0u64..10_000,
        ) {
            let (min, max) = (Duration::from_millis(min_ms), Duration::from_millis(min_ms + extra_ms));
            let mut r = Rng::new(seed);
            for _ in 0..16 {
                let d = r.duration_between(min, max);
                prop_assert!(d >= min && d <= max);
            }
        }
    }
}
