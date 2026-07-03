# wei-fmt

A small Rust CLI that turns integer wei amounts into decimal ether strings. It avoids floating point, so large values and the smallest wei unit stay exact.

```sh
cargo run --quiet -- 1234500000000000000
```
