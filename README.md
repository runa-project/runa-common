# runa-common &emsp; [![Build Status]][actions] [![msrv]][Rust 1.88]

[Build Status]: https://img.shields.io/github/actions/workflow/status/runa-project/runa-common/ci.yml?branch=main
[actions]: https://github.com/runa-project/runa-common/actions?query=branch%3Amain
[msrv]: https://img.shields.io/badge/msrv-1.88-lightgray.svg
[Rust 1.88]: https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/

Small, dependency-light building blocks shared by the [Runa Project](https://github.com/runa-project) crates.

| Crate                           | Purpose                                            |
| ------------------------------- | -------------------------------------------------- |
| [`runa-span`](crates/runa-span) | Byte-offset source spans. `no_std`, no allocation. |

## Development

The workspace forbids `unsafe` code.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all
```

#### License

<sup>Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT) at your option.</sup>

<sup>Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.</sup>
