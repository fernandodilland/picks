# picks

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![crates.io downloads](https://img.shields.io/crates/d/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![docs.rs](https://img.shields.io/docsrs/picks?style=social&logo=docsdotrs)](https://docs.rs/picks)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/picks/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/picks/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803552-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803552)

Random picks without repetition, already in order and without storing them.

```rust
use picks::Picks;

// 1,000 different rows of a billion, from the first to the last.
for row in Picks::new(1_000, 1_000_000_000, rand::rng())? {
    file.seek(SeekFrom::Start(row as u64 * ROW_SIZE))?;
    file.read_exact(&mut buffer)?;
}
```

The usual way is to draw the positions, store them and sort them. `picks` gives them one
by one from the lowest to the highest, with about 1 KB of memory for any amount. So you
can read a file, a table or a tape once and forwards.

## Usage

```sh
cargo add picks rand
```

If what you have is an iterator, pick its items directly:

```rust
use picks::PicksExt;

let words = ["one", "two", "three", "four", "five", "six"];
let picked: Vec<_> = words.iter().picks(3, words.len(), rand::rng())?.collect();

assert_eq!(picked.len(), 3); // for example, "one", "four" and "five"
```

It jumps from one to the next with `nth`, which in a slice takes no time.

`Picks` and `picks` take any generator of `rand` 0.10, or anything with the `Rng` of
`rand_core` 0.10. With a seeded one you get the same sample again, as long as you use the
same version of both crates. It works without `std` and without an allocator.

## What it promises

- Every set of positions is as likely as any other. It is exact, not nearly: all the
  decisions are made with whole numbers.
- The time depends on how many you pick, not on how many there are.
- Asking for more than there are is an error, not a panic.

## Paper

The proof that every set of positions is exactly as likely, the cost of the method, and what
the rounding of floating-point numbers does to the methods that skip positions are in a
preprint by
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Exact Random Sampling in Sorted Order and the Resolution of Floating-Point Skips"](https://doi.org/10.5281/zenodo.25803552), 2026.

To cite the paper or this crate, use [CITATION.cff](CITATION.cff).

## Before you use it

- **You have to know how many there are.** If you do not, use a reservoir, such as
  `sample` of [`IteratorRandom`](https://docs.rs/rand/latest/rand/seq/trait.IteratorRandom.html)
  in `rand`. If you know it only roughly, say more: the positions that do not exist are
  skipped, so you get fewer items, but all of them are still as likely.
- **The first one takes the longest.** Before it, the crate draws one number for each pick:
  about 3 ms for a million.
- **They are in order.** To deal cards or raffle prizes by turns, you need them shuffled.
- All the items are as likely. There are no weights.

## Speed

| | `picks` | `rand`, and sorting |
|---|---|---|
| 10 of 1,000 | 0.26 µs | 0.20 µs |
| 1,000 of 1,000,000 | 27 µs | 20 µs |
| 500,000 of 1,000,000 | 16 ms | 16 ms |
| 1,000,000 of 1,000,000,000 | 27 ms | 41 ms |

For a few picks, sorting is faster; what `picks` saves is the memory. Measured on a
computer with some other load, with `SmallRng` and
[evenbench](https://github.com/fernandodilland/evenbench): `cargo bench`.

The last row depends on the computer. On another one, for the
[preprint](https://doi.org/10.5281/zenodo.25803552), it was a tie: 36 ms and 35 ms.
There, the fastest method was [Hidden
Shuffle](https://proceedings.mlr.press/v130/shekelyan21a.html), which works with
floating-point numbers: `picks` needed between 1.8 and 2.6 times its cycles.

## How it is tested

- One test follows every possible result of the random decisions, adding up their
  probabilities: with up to 8 positions, all the samples are exactly as likely.
- With 5,000 samples of up to 2⁶⁴ − 1 positions, the first picks, the middle ones and the
  last ones follow their exact distribution, calculated apart with 60 digits.

It starts from the method of Robert Floyd, in
[Bentley and Floyd (1987)](https://doi.org/10.1145/30401.315746), which gives the picks
out of order. To have them in order, it counts how many fall in each half, and in each
half of a half, by tossing coins. Dividing the range is also the idea of
[Sanders and others (2018)](https://doi.org/10.1145/3157734).

## Minimum supported Rust version

Rust 1.88. The only dependency is `rand_core`.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/picks/discussions) for questions.

## License

[picks](https://github.com/fernandodilland/picks) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
