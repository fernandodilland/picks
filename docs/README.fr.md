# picks

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![crates.io downloads](https://img.shields.io/crates/d/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![docs.rs](https://img.shields.io/docsrs/picks?style=social&logo=docsdotrs)](https://docs.rs/picks)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/picks/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/picks/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803552-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803552)

Des tirages aléatoires sans répétition, déjà dans l'ordre et sans les stocker.

```rust
use picks::Picks;

// 1,000 different rows of a billion, from the first to the last.
for row in Picks::new(1_000, 1_000_000_000, rand::rng())? {
    file.seek(SeekFrom::Start(row as u64 * ROW_SIZE))?;
    file.read_exact(&mut buffer)?;
}
```

La méthode habituelle consiste à tirer les positions, à les stocker et à les trier. `picks`
les donne une par une, de la plus petite à la plus grande, avec environ 1 Ko de mémoire quelle
que soit la quantité. Vous pouvez ainsi lire un fichier, une table ou une bande une seule fois
et vers l'avant.

## Utilisation

```sh
cargo add picks rand
```

Si vous avez un itérateur, tirez directement ses éléments :

```rust
use picks::PicksExt;

let words = ["one", "two", "three", "four", "five", "six"];
let picked: Vec<_> = words.iter().picks(3, words.len(), rand::rng())?.collect();

assert_eq!(picked.len(), 3); // for example, "one", "four" and "five"
```

Il saute de l'un au suivant avec `nth`, ce qui est immédiat dans une slice.

`Picks` et `picks` acceptent n'importe quel générateur de `rand` 0.10, ou tout ce qui a le
`Rng` de `rand_core` 0.10. Avec un générateur initialisé par une graine, vous obtenez de
nouveau le même échantillon, tant que vous utilisez la même version des deux crates. Il
fonctionne sans `std` et sans allocateur.

## Ce qu'il promet

- Chaque ensemble de positions est aussi probable que n'importe quel autre. C'est exact, et
  non approximatif : toutes les décisions sont prises avec des nombres entiers.
- Le temps dépend du nombre d'éléments tirés, pas du nombre d'éléments existants.
- En demander plus qu'il n'y en a est une erreur, pas une panique.

## Article

La démonstration que tous les ensembles de positions ont exactement la même probabilité, le
coût de la méthode et l'effet de l'arrondi des nombres à virgule flottante sur les méthodes
qui sautent des positions se trouvent dans une prépublication de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) : ["Exact Random Sampling in Sorted Order and the Resolution of Floating-Point Skips"](https://doi.org/10.5281/zenodo.25803552), 2026 (en anglais).

Pour citer l'article ou ce crate, utilisez [CITATION.cff](../CITATION.cff).

## Avant de l'utiliser

- **Vous devez savoir combien il y en a.** Sinon, utilisez un réservoir, comme le `sample` de
  [`IteratorRandom`](https://docs.rs/rand/latest/rand/seq/trait.IteratorRandom.html)
  dans `rand`. Si vous ne le savez qu'à peu près, donnez un nombre plus grand : les positions
  qui n'existent pas sont sautées ; vous obtenez donc moins d'éléments, mais tous restent
  aussi probables.
- **Le premier est le plus long.** Avant lui, le crate tire un nombre pour chaque élément
  voulu : environ 3 ms pour un million.
- **Ils sont dans l'ordre.** Pour distribuer des cartes ou tirer des lots au sort à tour de
  rôle, il faut les mélanger.
- Tous les éléments sont aussi probables. Il n'y a pas de poids.

## Vitesse

| | `picks` | `rand`, et trier |
|---|---|---|
| 10 sur 1 000 | 0,26 µs | 0,20 µs |
| 1 000 sur 1 000 000 | 27 µs | 20 µs |
| 500 000 sur 1 000 000 | 16 ms | 16 ms |
| 1 000 000 sur 1 000 000 000 | 27 ms | 41 ms |

Pour quelques tirages, trier est plus rapide ; ce que `picks` économise, c'est la mémoire.
Mesuré sur un ordinateur ayant une autre charge légère, avec `SmallRng` et [evenbench](https://github.com/fernandodilland/evenbench) :
`cargo bench`.

La dernière ligne dépend de l'ordinateur. Sur un autre, pour la
[prépublication](https://doi.org/10.5281/zenodo.25803552), c'était une égalité : 36 ms
et 35 ms. La méthode la plus rapide y était [Hidden
Shuffle](https://proceedings.mlr.press/v130/shekelyan21a.html), qui utilise des nombres
à virgule flottante : `picks` a demandé de 1,8 à 2,6 fois ses cycles.

## Comment il est testé

- Un test suit tous les résultats possibles des décisions aléatoires en additionnant leurs
  probabilités : jusqu'à 8 positions, tous les échantillons sont exactement aussi probables.
- Avec 5 000 échantillons sur un maximum de 2⁶⁴ − 1 positions, les premiers tirages, ceux du
  milieu et les derniers suivent leur distribution exacte, calculée à part avec 60 chiffres.

Il part de la méthode de Robert Floyd, dans [Bentley et Floyd (1987)](https://doi.org/10.1145/30401.315746), qui donne les
tirages dans le désordre. Pour les avoir dans l'ordre, il compte combien tombent dans chaque
moitié, et dans chaque moitié de moitié, en lançant des pièces. Diviser l'intervalle est aussi
l'idée de [Sanders et autres (2018)](https://doi.org/10.1145/3157734).

## Version minimale de Rust prise en charge

Rust 1.88. La seule dépendance est `rand_core`.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/picks/discussions) pour
vos questions.

## Licence

[picks](https://github.com/fernandodilland/picks) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
