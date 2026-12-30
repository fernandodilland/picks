# picks

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![crates.io downloads](https://img.shields.io/crates/d/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![docs.rs](https://img.shields.io/docsrs/picks?style=social&logo=docsdotrs)](https://docs.rs/picks)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/picks/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/picks/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803552-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803552)

Escolhas aleatórias sem repetição, já em ordem e sem guardá-las.

```rust
use picks::Picks;

// 1,000 different rows of a billion, from the first to the last.
for row in Picks::new(1_000, 1_000_000_000, rand::rng())? {
    file.seek(SeekFrom::Start(row as u64 * ROW_SIZE))?;
    file.read_exact(&mut buffer)?;
}
```

O habitual é sortear as posições, guardá-las e ordená-las. O `picks` as dá uma a uma, da
menor à maior, com cerca de 1 KB de memória para qualquer quantidade. Assim você pode ler um
arquivo, uma tabela ou uma fita uma única vez e para a frente.

## Uso

```sh
cargo add picks rand
```

Se o que você tem é um iterador, escolha diretamente os itens dele:

```rust
use picks::PicksExt;

let words = ["one", "two", "three", "four", "five", "six"];
let picked: Vec<_> = words.iter().picks(3, words.len(), rand::rng())?.collect();

assert_eq!(picked.len(), 3); // for example, "one", "four" and "five"
```

Ele salta de um para o próximo com `nth`, o que em um slice não leva tempo.

`Picks` e `picks` aceitam qualquer gerador do `rand` 0.10, ou qualquer coisa com o `Rng` do
`rand_core` 0.10. Com um gerador com semente você obtém a mesma amostra outra vez, desde que
use a mesma versão dos dois crates. Funciona sem `std` e sem alocador.

## O que promete

- Todo conjunto de posições é tão provável quanto qualquer outro. É exato, não aproximado:
  todas as decisões são tomadas com números inteiros.
- O tempo depende de quantos você escolhe, não de quantos existem.
- Pedir mais do que existe é um erro, não um pânico.

## Artigo

A demonstração de que todos os conjuntos de posições têm exatamente a mesma probabilidade, o
custo do método e o que o arredondamento do ponto flutuante causa nos métodos que saltam
posições estão em um preprint de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Exact Random Sampling in Sorted Order and the Resolution of Floating-Point Skips"](https://doi.org/10.5281/zenodo.25803552), 2026 (em inglês).

Para citar o artigo ou este crate, use [CITATION.cff](../CITATION.cff).

## Antes de usar

- **Você precisa saber quantos existem.** Se não souber, use um reservatório, como o
  `sample` de [`IteratorRandom`](https://docs.rs/rand/latest/rand/seq/trait.IteratorRandom.html)
  no `rand`. Se souber só aproximadamente, diga a mais: as posições que não existem são
  puladas, então você obtém menos itens, mas todos continuam igualmente prováveis.
- **O primeiro é o que mais demora.** Antes dele, o crate sorteia um número para cada
  escolha: cerca de 3 ms para um milhão.
- **Eles vêm em ordem.** Para distribuir cartas ou sortear prêmios por turnos, você precisa
  deles embaralhados.
- Todos os itens são igualmente prováveis. Não há pesos.

## Velocidade

| | `picks` | `rand`, e ordenar |
|---|---|---|
| 10 de 1.000 | 0,26 µs | 0,20 µs |
| 1.000 de 1.000.000 | 27 µs | 20 µs |
| 500.000 de 1.000.000 | 16 ms | 16 ms |
| 1.000.000 de 1.000.000.000 | 27 ms | 41 ms |

Para poucas escolhas, ordenar é mais rápido; o que o `picks` economiza é memória. Medido em um
computador com alguma outra carga, com `SmallRng` e [evenbench](https://github.com/fernandodilland/evenbench): `cargo bench`.

A última linha depende do computador. Em outro, para o
[preprint](https://doi.org/10.5281/zenodo.25803552), foi um empate: 36 ms e 35 ms. Nele,
o método mais rápido foi o [Hidden
Shuffle](https://proceedings.mlr.press/v130/shekelyan21a.html), que trabalha com números
de ponto flutuante: o `picks` precisou de 1,8 a 2,6 vezes os ciclos dele.

## Como é testado

- Um teste percorre todos os resultados possíveis das decisões aleatórias, somando suas
  probabilidades: com até 8 posições, todas as amostras são exatamente igualmente prováveis.
- Com 5.000 amostras de até 2⁶⁴ − 1 posições, as primeiras escolhas, as do meio e as últimas
  seguem sua distribuição exata, calculada à parte com 60 dígitos.

Parte do método de Robert Floyd, em [Bentley e Floyd (1987)](https://doi.org/10.1145/30401.315746), que dá as escolhas fora
de ordem. Para tê-las em ordem, conta quantas caem em cada metade, e em cada metade de uma
metade, lançando moedas. Dividir o intervalo também é a ideia de
[Sanders e outros (2018)](https://doi.org/10.1145/3157734).

## Versão mínima de Rust suportada

Rust 1.88. A única dependência é `rand_core`.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/picks/discussions) para
perguntas.

## Licença

O [picks](https://github.com/fernandodilland/picks) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
