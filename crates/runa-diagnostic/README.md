# runa-diagnostic

Rendering of diagnostic messages as annotated source snippets.

`Diagnostic` pairs a message and a byte `Span` with source text and an optional origin path, rendering it through [annotate-snippets](https://crates.io/crates/annotate-snippets).

```rust
use runa_diagnostic::{Diagnostic, Span};

let report = Diagnostic::new("let x = ;", "expected expression", Span::new(8, 9))
    .with_path("main.rs")
    .to_string();

assert!(report.contains("main.rs"));
assert!(report.contains("expected expression"));
```

A span may end inside a multi-byte character, for example when its offsets come from a byte-oriented scanner. Rendering widens it to the nearest character boundaries.

The crate allocates the rendered report and contains no `unsafe` code.

#### License

<sup>Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT) at your option.</sup>

<sup>Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.</sup>
