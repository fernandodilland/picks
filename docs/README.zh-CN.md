# picks

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![crates.io downloads](https://img.shields.io/crates/d/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![docs.rs](https://img.shields.io/docsrs/picks?style=social&logo=docsdotrs)](https://docs.rs/picks)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/picks/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/picks/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803552-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803552)

不重复的随机抽取，结果已经有序，而且无需存储。

```rust
use picks::Picks;

// 1,000 different rows of a billion, from the first to the last.
for row in Picks::new(1_000, 1_000_000_000, rand::rng())? {
    file.seek(SeekFrom::Start(row as u64 * ROW_SIZE))?;
    file.read_exact(&mut buffer)?;
}
```

通常的做法是抽取位置、存储起来再排序。`picks` 从小到大逐个给出位置，无论数量多少，都只用约 1 KB 内存。这样，你只需向前读取一次文件、表或磁带。

## 用法

```sh
cargo add picks rand
```

如果你手上是一个迭代器，可以直接抽取其中的元素：

```rust
use picks::PicksExt;

let words = ["one", "two", "three", "four", "five", "six"];
let picked: Vec<_> = words.iter().picks(3, words.len(), rand::rng())?.collect();

assert_eq!(picked.len(), 3); // for example, "one", "four" and "five"
```

它用 `nth` 从一个元素跳到下一个，在切片中不花时间。

`Picks` 和 `picks` 接受 `rand` 0.10 的任何生成器，或任何实现了 `rand_core` 0.10 的 `Rng` 的类型。使用带种子的生成器时，只要两个 crate 的版本都不变，就能再次得到相同的样本。它不需要 `std`，也不需要分配器。

## 它的承诺

- 每一组位置出现的可能性都相同。这是精确的，而不是近似的：所有决定都用整数作出。
- 所需时间取决于抽取多少个，而不是总共有多少个。
- 要求的数量超过总数时返回错误，而不是 panic。

## 论文

每一组位置的概率完全相同的证明、该方法的开销，以及浮点数舍入对跳跃式抽样方法的影响，见 [Fernando Dilland](https://orcid.org/0009-0009-4639-2082) 的预印本 ["Exact Random Sampling in Sorted Order and the Resolution of Floating-Point Skips"](https://doi.org/10.5281/zenodo.25803552)（2026 年，英文）。

引用论文或这个 crate 时，请使用 [CITATION.cff](../CITATION.cff)。

## 使用之前

- **你必须知道总数。** 如果不知道，请使用蓄水池抽样，例如 `rand` 中 [`IteratorRandom`](https://docs.rs/rand/latest/rand/seq/trait.IteratorRandom.html) 的 `sample`。如果只知道大概，就说多一些：不存在的位置会被跳过，所以得到的元素会变少，但每个元素的可能性仍然相同。
- **第一个最慢。** 在给出它之前，本 crate 要为每个抽取的元素生成一个随机数：一百万个约需 3 ms。
- **它们是有序的。** 如果要发牌或轮流抽奖，需要先打乱顺序。
- 所有元素的可能性都相同。不支持权重。

## 速度

| | `picks` | `rand` 加排序 |
|---|---|---|
| 1,000 中取 10 | 0.26 µs | 0.20 µs |
| 1,000,000 中取 1,000 | 27 µs | 20 µs |
| 1,000,000 中取 500,000 | 16 ms | 16 ms |
| 1,000,000,000 中取 1,000,000 | 27 ms | 41 ms |

抽取数量少时，排序更快；`picks` 节省的是内存。使用 `SmallRng` 和 [evenbench](https://github.com/fernandodilland/evenbench) 在一台有少量其他负载的计算机上测得：`cargo bench`。

最后一行取决于计算机。在为[预印本](https://doi.org/10.5281/zenodo.25803552)使用的另一台计算机上，两者不相上下：36 ms 和 35 ms。在那里最快的方法是使用浮点数的 [Hidden Shuffle](https://proceedings.mlr.press/v130/shekelyan21a.html)，`picks` 所需的时钟周期是它的 1.8 到 2.6 倍。

## 它是如何测试的

- 一项测试遍历随机决定的所有可能结果，并累加它们的概率：在不超过 8 个位置时，所有样本的可能性完全相同。
- 从最多 2⁶⁴ − 1 个位置中抽取 5,000 个样本，最先、中间和最后抽到的位置都符合各自的精确分布，该分布另行以 60 位数字计算。

它以 [Bentley 和 Floyd (1987)](https://doi.org/10.1145/30401.315746) 中 Robert Floyd 的方法为基础，该方法给出的结果是无序的。为了得到有序的结果，它通过抛硬币来统计每一半以及每一半的一半中各有多少个。划分范围也是 [Sanders 等人 (2018)](https://doi.org/10.1145/3157734) 的思路。

## 最低支持的 Rust 版本

Rust 1.88。唯一的依赖是 `rand_core`。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/picks/discussions) 提问。

## 许可证

[picks](https://github.com/fernandodilland/picks) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
