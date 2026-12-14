# ELICIO

[![CI](https://github.com/labs-core/elicio/actions/workflows/rust.yml/badge.svg)](https://github.com/labs-core/elicio/actions/workflows/rust.yml)
![Standard](https://img.shields.io/badge/Rust-2021-blue)
![License](https://img.shields.io/badge/license-AGPL--3.0--or--later-green)

Desktop statistical analyzer for raw binary files written in Rust (`eframe` / `egui`).

## Purpose

Computes windowed Shannon entropy, reduced chi-squared (`chi2/df`), lag-1 circular serial correlation, mean Hamming weight, and n-gram uniqueness alongside global Kolmogorov-Smirnov, chi-squared, and Wald-Wolfowitz runs tests. Identifies anomalous regions against adaptive sigma thresholds, detects constant-byte padding runs, renders an interactive hex viewer, and exports 300 DPI PNG figures via Plotters. Operates as an interactive native GUI loading files through a desktop file dialog; no headless CLI batch mode is implemented.

## Installation

Required tools:

- Rust toolchain (`rustc`, `cargo`, edition 2021)

Build the release binary and run unit tests:

```sh
cargo build --release
cargo test
```

## Usage

Primary commands:

- `cargo run --release` — launches the `ELICIO` GUI window.
- `cargo test` — runs unit tests for padding-region detection.

Minimal verification example:

```sh
cargo test
```

Expected output:

```text
running 10 tests
test padding::tests::below_min_run_is_excluded ... ok
test padding::tests::detects_ff_run ... ok
test padding::tests::detects_zero_run ... ok
test padding::tests::empty_input_is_safe ... ok
test padding::tests::end_offset ... ok
test padding::tests::format_bytes ... ok
test padding::tests::groups_by_fill_byte ... ok
test padding::tests::is_single_range ... ok
test padding::tests::non_fill_bytes_are_excluded ... ok
test padding::tests::zero_min_run_returns_empty ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. All contributions require acceptance of the [Core Labs Contributor License Agreement](https://core.onl/cla/).

## License

GNU Affero General Public License v3.0 or later (`AGPL-3.0-or-later`).

Copyright (C) 2026 Manoel Augusto de Souza Serafim - Core Labs.

See [LICENSE](LICENSE) for the full license text.
