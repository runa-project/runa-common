# runa-span

Byte-offset source spans.

`Span` is a half-open range `[start, end)` of two `u32` offsets, eight bytes in total. It identifies a location in a source text, for example to report an error, and converts to a `Range` to index the original input without copying.

```rust
use runa_span::Span;

let source = "Hello, world!";
let hello = Span::new(0, 5);
let world = Span::new(7, 13);

assert_eq!(&source[hello.range_usize()], "Hello");
assert_eq!(&source[hello.to(world).range_usize()], "Hello, world!");
```

Sources longer than `u32::MAX` bytes cannot be addressed. Use `Span::try_from_usize` where offsets are produced to detect that case.

The crate is `#![no_std]`, does not allocate, and contains no `unsafe` code.

#### License

<sup>Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT) at your option.</sup>

<sup>Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.</sup>

