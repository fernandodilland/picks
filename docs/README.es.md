# picks

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![crates.io downloads](https://img.shields.io/crates/d/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![docs.rs](https://img.shields.io/docsrs/picks?style=social&logo=docsdotrs)](https://docs.rs/picks)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/picks/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/picks/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803552-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803552)

Elige al azar sin repetir, ya en orden y sin guardar nada.

```rust
use picks::Picks;

// 1,000 different rows of a billion, from the first to the last.
for row in Picks::new(1_000, 1_000_000_000, rand::rng())? {
    file.seek(SeekFrom::Start(row as u64 * ROW_SIZE))?;
    file.read_exact(&mut buffer)?;
}
```

Lo normal es sacar las posiciones al azar, guardarlas y ordenarlas. `picks` las da una por
una, de la menor a la mayor, con cerca de 1 KB de memoria para cualquier cantidad. Así
puedes leer un archivo, una tabla o una cinta una sola vez y hacia adelante.

## Uso

```sh
cargo add picks rand
```

Si lo que tienes es un iterador, elige directamente sus elementos:

```rust
use picks::PicksExt;

let words = ["one", "two", "three", "four", "five", "six"];
let picked: Vec<_> = words.iter().picks(3, words.len(), rand::rng())?.collect();

assert_eq!(picked.len(), 3); // for example, "one", "four" and "five"
```

Salta de uno al siguiente con `nth`, que en un slice no cuesta nada.

`Picks` y `picks` reciben cualquier generador de `rand` 0.10, o cualquier cosa con el `Rng`
de `rand_core` 0.10. Con uno sembrado obtienes otra vez la misma muestra, mientras uses la
misma versión de las dos bibliotecas. Funciona sin `std` y sin memoria dinámica.

## Qué promete

- Cualquier conjunto de posiciones es igual de probable que otro. Es exacto, no aproximado:
  las decisiones se toman con números enteros.
- El tiempo depende de cuántas eliges, no de cuántas hay.
- Pedir más de las que hay es un error, no un pánico.

## Artículo

La demostración de que todos los conjuntos de posiciones son exactamente igual de probables,
el costo del método y lo que el redondeo del punto flotante les hace a los métodos que
saltan posiciones están en un preprint de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Exact Random Sampling in Sorted Order and the Resolution of Floating-Point Skips"](https://doi.org/10.5281/zenodo.25803552), 2026 (en inglés).

Para citar el artículo o esta librería, usa [CITATION.cff](../CITATION.cff).

## Antes de usarla

- **Tienes que saber cuántos hay.** Si no lo sabes, usa un método de reserva, como `sample`
  de [`IteratorRandom`](https://docs.rs/rand/latest/rand/seq/trait.IteratorRandom.html) en
  `rand`. Si solo lo sabes más o menos, di de más: las posiciones que no existen se saltan,
  así que obtienes menos elementos, pero siguen siendo igual de probables.
- **La primera es la que más tarda.** Antes de darla, saca un número al azar por cada
  elegida: unos 3 ms para un millón.
- **Salen en orden.** Para repartir cartas o sortear premios por turnos, las necesitas
  revueltas.
- Los elementos son igual de probables. No hay pesos.

## Velocidad

| | `picks` | `rand`, y ordenar |
|---|---|---|
| 10 de 1,000 | 0.26 µs | 0.20 µs |
| 1,000 de 1,000,000 | 27 µs | 20 µs |
| 500,000 de 1,000,000 | 16 ms | 16 ms |
| 1,000,000 de 1,000,000,000 | 27 ms | 41 ms |

Para pocas, ordenar es más rápido; lo que `picks` ahorra es la memoria. Medido en una
computadora con otra carga, con `SmallRng` y
[evenbench](https://github.com/fernandodilland/evenbench): `cargo bench`.

La última fila depende de la computadora. En otra, para el
[preprint](https://doi.org/10.5281/zenodo.25803552), fue un empate: 36 ms y 35 ms. Ahí
el método más rápido fue [Hidden
Shuffle](https://proceedings.mlr.press/v130/shekelyan21a.html), que trabaja con números
de punto flotante: `picks` necesitó entre 1.8 y 2.6 veces sus ciclos.

## Cómo se prueba

- Una prueba sigue cada resultado posible de las decisiones al azar y suma sus
  probabilidades: con hasta 8 posiciones, las muestras son exactamente igual de probables.
- Con 5,000 muestras de hasta 2⁶⁴ − 1 posiciones, las primeras elegidas, las de en medio y
  las últimas siguen su distribución exacta, calculada aparte con 60 dígitos.

Parte del método de Robert Floyd, en
[Bentley y Floyd (1987)](https://doi.org/10.1145/30401.315746), que da las elegidas en
desorden. Para tenerlas en orden, cuenta cuántas caen en cada mitad, y en cada mitad de una
mitad, lanzando monedas. Dividir el rango es también la idea de
[Sanders y otros (2018)](https://doi.org/10.1145/3157734).

## Versión mínima de Rust

Rust 1.88. La única dependencia es `rand_core`.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/picks/discussions) para las preguntas.

## Licencia

[picks](https://github.com/fernandodilland/picks) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
