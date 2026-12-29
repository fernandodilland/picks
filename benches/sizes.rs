//! How long it takes to pick in order, against sorting the indices of `rand`.
//!
//! ```sh
//! cargo bench
//! ```
use evenbench::{Comparison, Rng};
use picks::Picks;
use rand::SeedableRng;
use rand::rngs::SmallRng;
use std::time::Duration;

fn main() {
    for (amount, total) in [
        (10, 1_000),
        (1_000, 1_000_000),
        (500_000, 1_000_000),
        (1_000_000, 1_000_000_000),
    ] {
        let report = Comparison::new(format!("{amount} of {total}"), Rng::u64)
            .arm("rand and sort", |seed| {
                let mut rng = SmallRng::seed_from_u64(*seed);
                let mut picks = rand::seq::index::sample(&mut rng, total, amount).into_vec();
                picks.sort_unstable();
                picks.into_iter().fold(0, |sum, pick| sum ^ pick)
            })
            .arm("picks", |seed| {
                let rng = SmallRng::seed_from_u64(*seed);
                Picks::new(amount, total, rng).map(|picks| picks.fold(0, |sum, pick| sum ^ pick))
            })
            .time_limit(Duration::from_secs(4))
            .rounds(20)
            .run();
        println!("{report}\n");
    }
}
