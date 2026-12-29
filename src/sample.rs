//! The numbers of the sample, from the lowest to the highest.

use crate::chance::Chance;

/// A sample in order, or everything else if that is less work.
#[derive(Debug, Clone)]
pub(crate) enum Sample {
    Picked(Sorted),
    Left {
        /// The numbers that are not in the sample.
        out: Sorted,
        next_out: Option<u64>,
        next: u64,
        remaining: u64,
    },
}

impl Sample {
    /// `amount` cannot be more than `total`.
    pub(crate) fn new(amount: u64, total: u64) -> Self {
        if amount <= total / 2 {
            Self::Picked(Sorted::new(amount, total))
        } else {
            Self::Left {
                out: Sorted::new(total - amount, total),
                next_out: None,
                next: 0,
                remaining: amount,
            }
        }
    }

    pub(crate) fn remaining(&self) -> u64 {
        match self {
            Self::Picked(sorted) => sorted.remaining,
            Self::Left { remaining, .. } => *remaining,
        }
    }

    pub(crate) fn next(&mut self, chance: &mut impl Chance) -> Option<u64> {
        match self {
            Self::Picked(sorted) => sorted.next(chance),
            Self::Left {
                out,
                next_out,
                next,
                remaining,
            } => {
                *remaining = remaining.checked_sub(1)?;
                loop {
                    if next_out.is_none_or(|out| out < *next) {
                        *next_out = out.next(chance);
                    }
                    *next += 1;
                    if *next_out != Some(*next - 1) {
                        return Some(*next - 1);
                    }
                }
            }
        }
    }
}

/// A sample in order.
///
/// It starts from the method of R. Floyd, in J. Bentley and R. Floyd, "Programming pearls:
/// a sample of brilliance", Communications of the ACM 30(9), 1987,
/// <https://doi.org/10.1145/30401.315746>. To pick `n` of `total`, for each `end` from
/// `total - n + 1` to `total` it draws a number below `end`, and adds it to the sample or,
/// if it was already there, adds `end - 1`.
///
/// Call the first `total - n` numbers the head and the other `n` the tail:
///
/// - What the sample has in the head are the different numbers among the draws that fall in
///   the head. All of them are equally likely, so to have them in order it is enough to
///   know how many fall in each half, in each half of a half, and so on: tossing coins.
/// - All the samples are equally likely, so what it has in the tail is any sample of the
///   tail with as many numbers as are still missing. It is picked in the same way.
#[derive(Debug, Clone)]
pub(crate) struct Sorted {
    remaining: u64,
    /// The first number of the current head, and how many it has.
    start: u64,
    head: u64,
    /// How long the tail is. It comes after the head.
    tail: u64,
    /// How many draws are in each part of the head that has not been reached. The part `i`
    /// has `2^i` numbers, and there is one for each bit of `head` that is 1.
    parts: Counts,
    /// The same for the upper halves inside the current part. Each has `2^i` numbers.
    halves: Counts,
    /// The last number, from the start of the head.
    last: u64,
}

impl Sorted {
    fn new(amount: u64, total: u64) -> Self {
        Self {
            remaining: amount,
            start: 0,
            head: 0,
            tail: total,
            parts: Counts::default(),
            halves: Counts::default(),
            last: 0,
        }
    }

    fn next(&mut self, chance: &mut impl Chance) -> Option<u64> {
        self.remaining.checked_sub(1)?;
        let (mut bits, mut count) = loop {
            if let Some((bits, count)) = self.halves.pop_smallest() {
                self.last = (self.last >> bits | 1) << bits;
                break (bits, count);
            }
            if let Some((bits, count)) = self.parts.pop_largest() {
                self.last = (self.head >> bits ^ 1) << bits;
                break (bits, count);
            }
            self.start += self.head;
            self.head = self.tail - self.remaining;
            self.tail = self.remaining;
            if self.head == 0 {
                // All of the tail is in the sample.
                self.start += 1;
                self.tail -= 1;
                self.remaining -= 1;
                return Some(self.start - 1);
            }
            for end in self.head..self.head + self.tail {
                let draw = chance.below(end + 1);
                if draw < self.head {
                    self.parts.add((draw ^ self.head).ilog2());
                }
            }
        };
        while bits > 0 && count > 1 {
            bits -= 1;
            let upper = chance.heads(count);
            if upper == count {
                self.last |= 1 << bits;
            } else {
                self.halves.set(bits, upper);
                count -= upper;
            }
        }
        // Either there is one draw, or all of them are the same number.
        self.last |= chance.bits(bits);
        self.remaining -= 1;
        Some(self.start + self.last)
    }
}

/// How many draws there are in ranges of `2^i` numbers.
#[derive(Debug, Clone)]
struct Counts {
    counts: [u64; 64],
    /// The bit `i` says if the count `i` is not zero.
    used: u64,
}

impl Default for Counts {
    fn default() -> Self {
        Self {
            counts: [0; 64],
            used: 0,
        }
    }
}

impl Counts {
    fn add(&mut self, i: u32) {
        self.set(i, self.counts[i as usize] + 1);
    }

    fn set(&mut self, i: u32, count: u64) {
        self.counts[i as usize] = count;
        self.used |= u64::from(count > 0) << i;
    }

    fn pop_smallest(&mut self) -> Option<(u32, u64)> {
        (self.used > 0).then(|| self.pop(self.used.trailing_zeros()))
    }

    fn pop_largest(&mut self) -> Option<(u32, u64)> {
        self.used.checked_ilog2().map(|i| self.pop(i))
    }

    fn pop(&mut self, i: u32) -> (u32, u64) {
        self.used ^= 1 << i;
        (i, core::mem::take(&mut self.counts[i as usize]))
    }
}

#[cfg(test)]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
mod tests {
    use super::Sample;
    use crate::chance::Chance;
    use std::collections::BTreeMap;
    use std::vec::Vec;

    /// Goes through every possible result of the random decisions, one path each time.
    #[derive(Default)]
    struct Every {
        /// What was decided at each point of this path, and between how many options.
        path: Vec<(u64, u64)>,
        depth: usize,
        probability: f64,
    }

    impl Every {
        fn decide(&mut self, options: u64) -> u64 {
            if self.depth == self.path.len() {
                self.path.push((0, options));
            }
            self.depth += 1;
            assert_eq!(self.path[self.depth - 1].1, options);
            self.path[self.depth - 1].0
        }

        /// Goes to the next path. Returns `false` after the last one.
        fn advance(&mut self) -> bool {
            self.path.truncate(self.depth);
            while let Some((decided, options)) = self.path.pop() {
                if decided + 1 < options {
                    self.path.push((decided + 1, options));
                    return true;
                }
            }
            false
        }
    }

    impl Chance for Every {
        fn below(&mut self, end: u64) -> u64 {
            self.probability /= end as f64;
            self.decide(end)
        }

        fn heads(&mut self, count: u64) -> u64 {
            let heads = self.decide(count + 1);
            for i in 0..heads {
                self.probability *= (count - i) as f64 / (i + 1) as f64;
            }
            self.probability /= (1_u64 << count) as f64;
            heads
        }

        fn bits(&mut self, bits: u32) -> u64 {
            self.below(1 << bits)
        }
    }

    /// This is not a test with random numbers: it adds up the probability of every path.
    #[test]
    fn all_the_samples_are_exactly_as_likely() {
        for total in 0..=8 {
            for amount in 0..=total {
                let mut every = Every::default();
                let mut samples = BTreeMap::new();
                loop {
                    (every.depth, every.probability) = (0, 1.0);
                    let mut sample = Sample::new(amount, total);
                    let mut picks = Vec::new();
                    while let Some(pick) = sample.next(&mut every) {
                        picks.push(pick);
                        assert_eq!(sample.remaining(), amount - picks.len() as u64);
                    }
                    assert_eq!(picks.len() as u64, amount);
                    assert!(picks.is_sorted_by(|a, b| a < b), "{picks:?}");
                    assert!(picks.iter().all(|pick| *pick < total), "{picks:?}");
                    *samples.entry(picks).or_insert(0.0) += every.probability;
                    if !every.advance() {
                        break;
                    }
                }
                // The binomial coefficient.
                let count = (0..amount).fold(1, |count, i| count * (total - i) / (i + 1));
                assert_eq!(samples.len() as u64, count);
                for (picks, probability) in samples {
                    let error = probability * count as f64 - 1.0;
                    assert!(error.abs() < 1e-12, "{picks:?} of {total}: {probability}");
                }
            }
        }
    }
}
