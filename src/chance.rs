//! The random decisions, all of them exact.

use rand_core::Rng;

pub(crate) trait Chance {
    /// A number from 0 to `end`, without including it.
    fn below(&mut self, end: u64) -> u64;

    /// How many heads there are after tossing `count` coins.
    fn heads(&mut self, count: u64) -> u64;

    /// A number of up to 63 bits.
    fn bits(&mut self, bits: u32) -> u64;
}

impl<R: Rng> Chance for R {
    /// The method of D. Lemire, "Fast random integer generation in an interval", ACM
    /// Transactions on Modeling and Computer Simulation 29(1), 2019,
    /// <https://doi.org/10.1145/3230636>.
    #[allow(clippy::cast_possible_truncation)]
    fn below(&mut self, end: u64) -> u64 {
        let mut product = u128::from(self.next_u64()) * u128::from(end);
        if (product as u64) < end {
            let extra = end.wrapping_neg() % end;
            while (product as u64) < extra {
                product = u128::from(self.next_u64()) * u128::from(end);
            }
        }
        (product >> 64) as u64
    }

    fn heads(&mut self, count: u64) -> u64 {
        let words = (0..count / 64).map(|_| u64::from(self.next_u64().count_ones()));
        let heads: u64 = words.sum();
        match count % 64 {
            0 => heads,
            left => heads + u64::from((self.next_u64() >> (64 - left)).count_ones()),
        }
    }

    fn bits(&mut self, bits: u32) -> u64 {
        self.next_u64().checked_shr(64 - bits).unwrap_or(0)
    }
}

#[cfg(test)]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
mod tests {
    use super::Chance;
    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    /// The chi-squared statistic of `counts` against equal parts.
    fn unevenness(counts: &[u32]) -> f64 {
        let expected = f64::from(counts.iter().sum::<u32>()) / counts.len() as f64;
        counts
            .iter()
            .map(|n| (f64::from(*n) - expected).powi(2) / expected)
            .sum()
    }

    #[test]
    fn numbers_are_even() {
        let mut rng = SmallRng::seed_from_u64(1);
        // Without the rejection, the last one would give some thirds twice as often.
        for end in [3, 6, 3 << 40, 3 << 62] {
            let mut counts = [0; 3];
            for _ in 0..30_000 {
                let number = rng.below(end);
                assert!(number < end);
                counts[(number / (end / 3)) as usize] += 1;
            }
            assert!(unevenness(&counts) < 18.4, "{end}: {counts:?}"); // 1 in 10,000
            // The remainders too.
            let mut counts = [0; 3];
            (0..30_000).for_each(|_| counts[(rng.below(end) % 3) as usize] += 1);
            assert!(unevenness(&counts) < 18.4, "{end}: {counts:?}");
        }
        assert_eq!(rng.below(1), 0);
    }

    #[test]
    fn coins_are_fair() {
        let mut rng = SmallRng::seed_from_u64(2);
        for count in [1, 2, 63, 64, 65, 128, 1000] {
            let mut heads = 0;
            let mut squares = 0.0;
            for _ in 0..10_000 {
                let some = rng.heads(count);
                assert!(some <= count);
                heads += some;
                squares += (some as f64 - count as f64 / 2.0).powi(2);
            }
            let deviation = (count as f64 / 4.0 / 10_000.0).sqrt();
            let mean = heads as f64 / 10_000.0;
            assert!(
                (mean - count as f64 / 2.0).abs() < 4.0 * deviation,
                "{count}: {mean}"
            );
            let variance = squares / 10_000.0 / (count as f64 / 4.0);
            assert!((variance - 1.0).abs() < 0.06, "{count}: {variance}");
        }
        assert_eq!(rng.heads(0), 0);
    }

    #[test]
    fn bits_are_even() {
        let mut rng = SmallRng::seed_from_u64(3);
        let mut counts = [0; 8];
        (0..80_000).for_each(|_| counts[rng.bits(3) as usize] += 1);
        assert!(unevenness(&counts) < 29.9, "{counts:?}");
        assert_eq!(rng.bits(0), 0);
        assert!((0..100).any(|_| rng.bits(63) >> 62 == 1));
        assert!((0..100).all(|_| rng.bits(63) >> 63 == 0));
    }
}
