//! Random picks without repetition, already in order and without storing them.
//!
//! The usual way to read some random rows of a file once and forwards is to draw their
//! positions, store them and sort them. This crate gives them one by one from the lowest to
//! the highest, with about 1 KB of memory for any amount:
//!
//! ```
//! use picks::Picks;
//!
//! // 1,000 different rows of a billion, from the first to the last.
//! let mut next = 0;
//! for row in Picks::new(1_000, 1_000_000_000, rand::rng())? {
//!     assert!((next..1_000_000_000).contains(&row));
//!     next = row + 1;
//! }
//! # Ok::<(), picks::TooMany>(())
//! ```
//!
//! With [`PicksExt`], you can pick the items of any iterator:
//!
//! ```
//! use picks::PicksExt;
//!
//! let words = ["one", "two", "three", "four", "five", "six"];
//! let picked: Vec<_> = words.iter().picks(3, words.len(), rand::rng())?.collect();
//!
//! assert_eq!(picked.len(), 3); // for example, "one", "four" and "five"
//! # Ok::<(), picks::TooMany>(())
//! ```
//!
//! # What it promises
//!
//! - Every set of positions is as likely as any other. It is exact, not nearly: all the
//!   decisions are made with whole numbers. Of course, that depends on the generator.
//! - The time depends on how many are picked, not on how many there are. Before the first
//!   one, it draws a random number for each of them. If they are more than half, it draws
//!   the ones that are left out instead.
//! - With the same generator, seed and version of this crate, the sample is the same. A new
//!   major version can change it.
//!
//! # Method
//!
//! It starts from the method of Robert Floyd, in J. Bentley and R. Floyd, "Programming
//! pearls: a sample of brilliance", Communications of the ACM 30(9), 1987,
//! <https://doi.org/10.1145/30401.315746>, which gives the picks out of order. To have them
//! in order, it does not keep his draws, only how many fall in each half, and in each half
//! of a half, which is decided by tossing coins when they are needed. Dividing the range is
//! also the idea of P. Sanders and others, "Efficient parallel random sampling", ACM
//! Transactions on Mathematical Software 44(3), 2018, <https://doi.org/10.1145/3157734>.
#![no_std]

#[cfg(test)]
extern crate std;

mod chance;
mod sample;

use core::fmt;
use core::iter::FusedIterator;
use rand_core::Rng;
use sample::Sample;

/// The positions of a random sample, from the lowest to the highest.
///
/// It takes a generator by value or as `&mut`.
#[derive(Debug, Clone)]
pub struct Picks<R> {
    sample: Sample,
    rng: R,
}

impl<R: Rng> Picks<R> {
    /// Picks `amount` different numbers from 0 to `total`, without including it.
    ///
    /// # Errors
    ///
    /// If `amount` is more than `total`.
    pub fn new(amount: usize, total: usize, rng: R) -> Result<Self, TooMany> {
        if amount > total {
            return Err(TooMany { amount, total });
        }
        Ok(Self {
            sample: Sample::new(amount as u64, total as u64),
            rng,
        })
    }
}

impl<R> Picks<R> {
    /// They are never more than `total`, which is a `usize`.
    #[allow(clippy::cast_possible_truncation)]
    fn remaining(&self) -> usize {
        self.sample.remaining() as usize
    }
}

impl<R: Rng> Iterator for Picks<R> {
    type Item = usize;

    #[allow(clippy::cast_possible_truncation)]
    fn next(&mut self) -> Option<usize> {
        self.sample.next(&mut self.rng).map(|pick| pick as usize)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining(), Some(self.remaining()))
    }
}

impl<R: Rng> ExactSizeIterator for Picks<R> {}
impl<R: Rng> FusedIterator for Picks<R> {}

/// Adds [`picks`](Self::picks) to all the iterators.
pub trait PicksExt: Iterator + Sized {
    /// Picks `amount` random items of an iterator that has `total`, in their order.
    ///
    /// It goes from one to the next with [`nth`](Iterator::nth), so in a slice it jumps, but
    /// the lines of a file have to be read.
    ///
    /// If there are more items than `total`, the rest are never picked. If there are fewer,
    /// it gives fewer than `amount`, and all of them are still as likely.
    ///
    /// # Errors
    ///
    /// If `amount` is more than `total`.
    fn picks<R: Rng>(
        self,
        amount: usize,
        total: usize,
        rng: R,
    ) -> Result<Picked<Self, R>, TooMany> {
        Ok(Picked {
            picks: Picks::new(amount, total, rng)?,
            items: self,
            next: 0,
        })
    }
}

impl<I: Iterator> PicksExt for I {}

/// Random items of an iterator, returned by [`PicksExt::picks`].
#[derive(Debug, Clone)]
pub struct Picked<I, R> {
    picks: Picks<R>,
    items: I,
    /// The position of the next item of `items`.
    next: usize,
}

impl<I: Iterator, R: Rng> Iterator for Picked<I, R> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        let pick = self.picks.next()?;
        let item = self.items.nth(pick - self.next);
        self.next = pick + 1;
        if item.is_none() {
            // There were fewer than `total`.
            self.picks.sample = Sample::new(0, 0);
        }
        item
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.picks.remaining()))
    }
}

impl<I: Iterator, R: Rng> FusedIterator for Picked<I, R> {}

/// There are fewer items than the ones to pick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooMany {
    /// How many had to be picked.
    pub amount: usize,
    /// How many there are.
    pub total: usize,
}

impl fmt::Display for TooMany {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot pick {} of {}", self.amount, self.total)
    }
}

impl core::error::Error for TooMany {}
