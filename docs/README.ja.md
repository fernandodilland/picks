# picks

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![crates.io downloads](https://img.shields.io/crates/d/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![docs.rs](https://img.shields.io/docsrs/picks?style=social&logo=docsdotrs)](https://docs.rs/picks)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/picks/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/picks/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803552-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803552)

重複のない無作為抽出を、はじめから順番どおりに、保存せずに行います。

```rust
use picks::Picks;

// 1,000 different rows of a billion, from the first to the last.
for row in Picks::new(1_000, 1_000_000_000, rand::rng())? {
    file.seek(SeekFrom::Start(row as u64 * ROW_SIZE))?;
    file.read_exact(&mut buffer)?;
}
```

普通は、位置を無作為に選び、保存してから並べ替えます。`picks` は位置を小さいものから順に 1 つずつ返し、使うメモリは個数にかかわらず約 1 KB です。そのため、ファイルや表やテープを、前へ向かって 1 回読むだけで済みます。

## 使い方

```sh
cargo add picks rand
```

イテレータがある場合は、その要素を直接選べます。

```rust
use picks::PicksExt;

let words = ["one", "two", "three", "four", "five", "six"];
let picked: Vec<_> = words.iter().picks(3, words.len(), rand::rng())?.collect();

assert_eq!(picked.len(), 3); // for example, "one", "four" and "five"
```

次の要素へは `nth` で移動します。スライスでは時間がかかりません。

`Picks` と `picks` は、`rand` 0.10 の任意の乱数生成器、または `rand_core` 0.10 の `Rng` を持つものを受け取ります。シードを指定した生成器なら、両方のクレートの同じバージョンを使う限り、同じ標本が再び得られます。`std` もアロケータもなしで動作します。

## 約束すること

- どの位置の組み合わせも、同じ確率で選ばれます。近似ではなく厳密です。すべての判断を整数で行います。
- 所要時間は、全体の数ではなく、選ぶ数によって決まります。
- 全体の数より多く要求した場合は、パニックではなくエラーになります。

## 論文

どの位置の組も厳密に同じ確率になることの証明、この方法の計算量、そして位置を飛ばしていく方法に浮動小数点数の丸めが与える影響は、[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) のプレプリント ["Exact Random Sampling in Sorted Order and the Resolution of Floating-Point Skips"](https://doi.org/10.5281/zenodo.25803552)（2026 年、英語）にまとめてあります。

論文またはこのクレートを引用するときは、[CITATION.cff](../CITATION.cff) を使ってください。

## 使う前に

- **全体の数を知っている必要があります。** わからない場合は、`rand` の [`IteratorRandom`](https://docs.rs/rand/latest/rand/seq/trait.IteratorRandom.html) の `sample` のような、リザーバ方式を使ってください。おおよそしかわからない場合は、多めに指定してください。存在しない位置は飛ばされるため、得られる要素は少なくなりますが、どの要素も同じ確率のままです。
- **最初の 1 つに最も時間がかかります。** その前に、選ぶ数だけ乱数を引くためです。百万個で約 3 ms です。
- **順番どおりに出てきます。** カードを配ったり、順番に賞品を抽選したりするには、シャッフルが必要です。
- どの要素も同じ確率です。重みはありません。

## 速度

| | `picks` | `rand` で選んで並べ替え |
|---|---|---|
| 1,000 個から 10 個 | 0.26 µs | 0.20 µs |
| 1,000,000 個から 1,000 個 | 27 µs | 20 µs |
| 1,000,000 個から 500,000 個 | 16 ms | 16 ms |
| 1,000,000,000 個から 1,000,000 個 | 27 ms | 41 ms |

少数を選ぶ場合は、並べ替えのほうが高速です。`picks` が節約するのはメモリです。ほかの負荷が少しあるコンピュータで、`SmallRng` と [evenbench](https://github.com/fernandodilland/evenbench) を使って計測しました：`cargo bench`。

最後の行はコンピュータによって変わります。[プレプリント](https://doi.org/10.5281/zenodo.25803552)のために別のコンピュータで測ったときは、36 ms と 35 ms でほぼ同じでした。そこで最も速かったのは浮動小数点数を使う [Hidden Shuffle](https://proceedings.mlr.press/v130/shekelyan21a.html) で、`picks` が必要としたサイクル数はその 1.8 倍から 2.6 倍でした。

## テスト方法

- あるテストは、無作為な判断のすべての結果をたどり、その確率を足し合わせます。8 個までの位置では、すべての標本の確率が厳密に等しくなります。
- 最大 2⁶⁴ − 1 個の位置からの 5,000 個の標本で、最初、中間、最後に選ばれたものは、別に 60 桁で計算した厳密な分布に従います。

出発点は、[Bentley と Floyd (1987)](https://doi.org/10.1145/30401.315746) にある Robert Floyd の手法です。この手法では選ばれたものが順不同で出てきます。順番どおりにするため、コインを投げて、各半分に、さらにその半分にいくつ入るかを数えます。範囲を分割する考え方は [Sanders ほか (2018)](https://doi.org/10.1145/3157734) にもあります。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存するのは `rand_core` だけです。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/picks/discussions) をご利用ください。

## ライセンス

[picks](https://github.com/fernandodilland/picks) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
