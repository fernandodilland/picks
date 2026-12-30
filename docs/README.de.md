# picks

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![crates.io downloads](https://img.shields.io/crates/d/picks?style=social&logo=rust)](https://crates.io/crates/picks)
[![docs.rs](https://img.shields.io/docsrs/picks?style=social&logo=docsdotrs)](https://docs.rs/picks)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/picks/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/picks/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803552-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803552)

Zufällige Auswahl ohne Wiederholung, schon in Reihenfolge und ohne sie zu speichern.

```rust
use picks::Picks;

// 1,000 different rows of a billion, from the first to the last.
for row in Picks::new(1_000, 1_000_000_000, rand::rng())? {
    file.seek(SeekFrom::Start(row as u64 * ROW_SIZE))?;
    file.read_exact(&mut buffer)?;
}
```

Üblicherweise zieht man die Positionen, speichert und sortiert sie. `picks` liefert sie eine
nach der anderen, von der kleinsten zur größten, mit etwa 1 KB Speicher für jede Menge. So
kannst du eine Datei, eine Tabelle oder ein Band einmal und vorwärts lesen.

## Verwendung

```sh
cargo add picks rand
```

Wenn du einen Iterator hast, wähle seine Elemente direkt:

```rust
use picks::PicksExt;

let words = ["one", "two", "three", "four", "five", "six"];
let picked: Vec<_> = words.iter().picks(3, words.len(), rand::rng())?.collect();

assert_eq!(picked.len(), 3); // for example, "one", "four" and "five"
```

Es springt mit `nth` von einem zum nächsten, was in einem Slice keine Zeit kostet.

`Picks` und `picks` nehmen jeden Generator von `rand` 0.10 oder alles mit dem `Rng` von
`rand_core` 0.10. Mit einem Generator mit Seed bekommst du dieselbe Stichprobe wieder, solange
du dieselbe Version beider Crates verwendest. Es funktioniert ohne `std` und ohne Allokator.

## Was es verspricht

- Jede Menge von Positionen ist so wahrscheinlich wie jede andere. Das gilt exakt, nicht nur
  annähernd: Alle Entscheidungen werden mit ganzen Zahlen getroffen.
- Die Zeit hängt davon ab, wie viele du auswählst, nicht davon, wie viele es gibt.
- Mehr zu verlangen, als es gibt, ist ein Fehler und keine Panic.

## Artikel

Der Beweis, dass jede Menge von Positionen genau gleich wahrscheinlich ist, die Kosten des
Verfahrens und die Wirkung der Rundung von Gleitkommazahlen auf Verfahren, die Positionen
überspringen, stehen in einem Preprint von
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Exact Random Sampling in Sorted Order and the Resolution of Floating-Point Skips"](https://doi.org/10.5281/zenodo.25803552), 2026 (auf Englisch).

Um den Artikel oder dieses Crate zu zitieren, verwende [CITATION.cff](../CITATION.cff).

## Bevor du es verwendest

- **Du musst wissen, wie viele es gibt.** Wenn nicht, nimm ein Reservoir, etwa `sample` von
  [`IteratorRandom`](https://docs.rs/rand/latest/rand/seq/trait.IteratorRandom.html)
  in `rand`. Weißt du es nur ungefähr, gib mehr an: Positionen, die es nicht gibt, werden
  übersprungen; du bekommst also weniger Elemente, aber alle bleiben gleich wahrscheinlich.
- **Das erste dauert am längsten.** Davor zieht das Crate für jede Auswahl eine Zahl: etwa
  3 ms für eine Million.
- **Sie sind in Reihenfolge.** Um Karten auszuteilen oder Preise reihum zu verlosen, musst du
  sie mischen.
- Alle Elemente sind gleich wahrscheinlich. Es gibt keine Gewichte.

## Geschwindigkeit

| | `picks` | `rand`, und sortieren |
|---|---|---|
| 10 von 1.000 | 0,26 µs | 0,20 µs |
| 1.000 von 1.000.000 | 27 µs | 20 µs |
| 500.000 von 1.000.000 | 16 ms | 16 ms |
| 1.000.000 von 1.000.000.000 | 27 ms | 41 ms |

Bei wenigen ist Sortieren schneller; was `picks` spart, ist der Speicher. Gemessen auf einem
Computer mit etwas anderer Last, mit `SmallRng` und [evenbench](https://github.com/fernandodilland/evenbench): `cargo bench`.

Die letzte Zeile hängt vom Computer ab. Auf einem anderen, für den
[Preprint](https://doi.org/10.5281/zenodo.25803552), war es ein Gleichstand: 36 ms und
35 ms. Dort war das schnellste Verfahren [Hidden
Shuffle](https://proceedings.mlr.press/v130/shekelyan21a.html), das mit Gleitkommazahlen
arbeitet: `picks` brauchte das 1,8- bis 2,6-Fache seiner Taktzyklen.

## Wie es getestet wird

- Ein Test verfolgt jedes mögliche Ergebnis der Zufallsentscheidungen und addiert ihre
  Wahrscheinlichkeiten: Bei bis zu 8 Positionen sind alle Stichproben exakt gleich
  wahrscheinlich.
- Bei 5.000 Stichproben aus bis zu 2⁶⁴ − 1 Positionen folgen die ersten, die mittleren und die
  letzten Treffer ihrer exakten Verteilung, die getrennt mit 60 Stellen berechnet wurde.

Es geht von der Methode von Robert Floyd in [Bentley und Floyd (1987)](https://doi.org/10.1145/30401.315746) aus, die die
Auswahl ungeordnet liefert. Um sie in Reihenfolge zu haben, zählt es durch Münzwürfe, wie viele
in jede Hälfte fallen, und in jede Hälfte einer Hälfte. Den Bereich zu teilen ist auch die Idee
von [Sanders und anderen (2018)](https://doi.org/10.1145/3157734).

## Minimal unterstützte Rust-Version

Rust 1.88. Die einzige Abhängigkeit ist `rand_core`.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/picks/discussions) für
Fragen.

## Lizenz

[picks](https://github.com/fernandodilland/picks) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
