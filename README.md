# eaa-wcag-conformance-report

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/Trysac/sk066-eaa-wcag-conformance-report/actions/workflows/ci.yml/badge.svg)](https://github.com/Trysac/sk066-eaa-wcag-conformance-report/actions/workflows/ci.yml)

Audit HTML and templates against WCAG 2.2 AA and produce a per-criterion conformance report plus an accessibility statement draft for EAA. Not legal advice. Use before EU releases

## Problem

Describe in two or three sentences the concrete problem this utility solves, who hits it, and what
they do today without it. Replace this paragraph when the first real feature lands.

## Install

```sh
cargo add trysac-eaa-wcag-conformance-report --git https://github.com/Trysac/sk066-eaa-wcag-conformance-report
```

Requires Rust 1.88 or newer. No dependencies outside the standard library.

## Usage

```rust
use eaa_wcag_conformance_report::{Error, normalize};

// normalize trims surrounding whitespace and lower-cases the text.
assert_eq!(normalize("  Hello World ").as_deref(), Ok("hello world"));

// Blank input is rejected explicitly instead of returning an empty string.
assert_eq!(eaa_wcag_conformance_report::normalize("   "), Err(Error::Blank));
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) and [decisions](docs/decisions/)
- [Testing](docs/TESTING.md) and [security](docs/SECURITY.md)
- [Project record](docs/PROJECT.md) and [stack](docs/STACK.md)
- [Changelog](CHANGELOG.md) and [contributing guide](CONTRIBUTING.md)

## License

[MIT](LICENSE) (c) 2026 Miguel Gomez
