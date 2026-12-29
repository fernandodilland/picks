//! The picks with real random numbers.
#![allow(clippy::cast_precision_loss)]
use picks::{Picks, PicksExt, TooMany};
use proptest::prelude::*;
use rand::SeedableRng;
use rand::rngs::SmallRng;

/// The positions against their exact distribution, calculated with `positions.py`.
#[test]
fn positions_have_their_exact_distribution() {
    let mut rng = SmallRng::seed_from_u64(1);
    let mut count = 0;
    for line in include_str!("data/positions.txt").lines() {
        let fields: Vec<_> = line.split(' ').collect();
        let [amount, total, place] = [0, 1, 2].map(|i| fields[i].parse().unwrap());
        let ranges: Vec<(usize, f64)> = fields[3..]
            .iter()
            .map(|field| field.split_once(':').unwrap())
            .map(|(last, probability)| (last.parse().unwrap(), probability.parse().unwrap()))
            .collect();
        let mut found = vec![0_u32; ranges.len()];
        for _ in 0..5000 {
            let pick = Picks::new(amount, total, &mut rng)
                .unwrap()
                .nth(place - 1)
                .unwrap();
            found[ranges.partition_point(|(last, _)| *last < pick)] += 1;
        }
        let unevenness: f64 = ranges
            .iter()
            .zip(&found)
            .map(|((_, probability), found)| {
                let expected = probability * 5000.0;
                (f64::from(*found) - expected).powi(2) / expected
            })
            .sum();
        // With 9 degrees of freedom, a right sample goes over this 1 time in 10,000.
        assert!(unevenness < 33.7, "{unevenness}: {found:?} for {line}");
        count += 1;
    }
    assert_eq!(count, 18);
}

#[test]
fn the_edges() {
    let rng = || SmallRng::seed_from_u64(2);
    let all = |amount, total| {
        Picks::new(amount, total, rng())
            .unwrap()
            .collect::<Vec<_>>()
    };
    assert_eq!(all(0, 0), []);
    assert_eq!(all(0, 10), []);
    assert_eq!(all(1, 1), [0]);
    assert_eq!(all(10, 10), (0..10).collect::<Vec<_>>());
    assert_eq!(all(9, 10).len(), 9);
    assert_eq!(all(1, usize::MAX).len(), 1);
    // The memory does not depend on how many there are.
    assert_eq!(
        Picks::new(usize::MAX, usize::MAX, rng()).unwrap().nth(5),
        Some(5)
    );
    assert!(size_of::<Picks<()>>() < 1200);

    let error = Picks::new(4, 3, rng()).unwrap_err();
    assert_eq!(
        error,
        TooMany {
            amount: 4,
            total: 3
        }
    );
    assert_eq!(error.to_string(), "cannot pick 4 of 3");
    assert!([1, 2, 3].iter().picks(4, 3, rng()).is_err());
}

#[test]
fn items_of_an_iterator() {
    let rng = || SmallRng::seed_from_u64(3);
    let names: Vec<_> = (0..1000).map(|n| format!("name {n}")).collect();
    let picked: Vec<_> = names.iter().picks(20, 1000, rng()).unwrap().collect();
    let same: Vec<_> = Picks::new(20, 1000, rng())
        .unwrap()
        .map(|i| &names[i])
        .collect();
    assert_eq!(picked, same);

    // If there are fewer items than expected, it ends, and does not start again.
    let mut short = (0..500).picks(20, 1000, rng()).unwrap();
    assert_eq!(short.size_hint(), (0, Some(20)));
    let picked: Vec<_> = short.by_ref().collect();
    let expected: Vec<_> = Picks::new(20, 1000, rng())
        .unwrap()
        .filter(|i| *i < 500)
        .collect();
    assert_eq!(picked, expected);
    assert_eq!((short.next(), short.size_hint()), (None, (0, Some(0))));
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn every_sample_is_in_order(
        (amount, total) in prop_oneof![
            (0..300_usize).prop_flat_map(|total| (0..=total, Just(total))),
            (0..300_usize, 300..=usize::MAX),
        ],
        seed: u64,
    ) {
        let mut picks = Picks::new(amount, total, SmallRng::seed_from_u64(seed)).unwrap();
        let mut start = 0;
        for left in (0..amount).rev() {
            let pick = picks.next().unwrap();
            prop_assert!((start..total).contains(&pick));
            start = pick + 1;
            prop_assert_eq!(picks.len(), left);
        }
        prop_assert_eq!(picks.next(), None);
        prop_assert_eq!(picks.next(), None);
    }
}
