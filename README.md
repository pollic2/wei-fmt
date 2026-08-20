# wei-fmt

A small Rust CLI that turns integer wei amounts into decimal ether strings. It avoids floating point, so large values and the smallest wei unit stay exact.

Trailing zeroes in the fractional part are removed; whole values print without a decimal point.

```sh
cargo run --quiet -- 1234500000000000000
```

The command prints:

```text
1.2345
```
