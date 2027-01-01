# const-export

[Source](https://github.com/SuperInstance/const-export) · [API docs](https://docs.rs/const-export) · [crates.io](https://crates.io/crates/const-export)

`const-export` packs a Boolean function into a byte table and emits a small Rust or C evaluator. The emitted code indexes the table. It does not contain the original expression.

`export` is refused unless the caller passes `checked = true`. That flag is a caller statement. This crate does not run the check on the `export` path. `frozen-guard` is the usual checker. The Boolean you pass here is the caller's statement that the check passed.

`export_verified` is a separate path. It replays the table against a predicate and refuses to emit unless every encoding matches.

## Install

```sh
cargo add const-export
```

Library name: `const_export`.

## Level 1 — pack and evaluate

```rust
use const_export::{eval, pack};

let table = pack(4, |encoding| {
    encoding & 0b0111 == 0b0111 && encoding & 0b1000 == 0
}).unwrap();

assert!(eval(&table, 0b0111).unwrap());
assert!(!eval(&table, 0b1111).unwrap());
assert_eq!(table.bytes.len(), 2);
```

Bit `i` of the function is stored in byte `i / 8`, bit `i % 8`. A 4-bit function fits in 2 bytes. A 16-bit function uses 8192 bytes.

## Level 2 — emit only after a check

```rust
use const_export::export;

let artifact = export("allow", &table, true).unwrap();
println!("{}", artifact.rust);
println!("{}", artifact.c);
println!("{}", artifact.header);
```

The Rust artifact defines a `const` byte array and a function `allow(encoding) -> Option<bool>`. `None` means the encoding is outside the table. `Some(true)` and `Some(false)` are the table values. The C artifact defines a byte array and `int allow_eval(unsigned encoding)`. It returns `1` for true, `0` for false, and `-1` for an out-of-range encoding. The C fragment has no include guard and no prototype. `artifact.header` is the matching header: an include guard and `int allow_eval(unsigned encoding);`. A header makes the fragment callable from another translation unit. Include the header, compile the fragment as its own file, and link the two. The C code uses `unsigned`, so the header does not include `stdint.h`. The name must start with an ASCII letter or `_`, and the rest must be ASCII letters, digits, or `_`. Rust keywords and C keywords are refused, including `type`, `match`, `if`, `int`, and `unsigned`. `allow` and `_ok` are accepted.

`export("allow", &table, false)` returns an error and emits nothing.

## Level 3 — replay the table

`replay(&table, predicate)` walks every encoding and reports the first mismatch. Use it to verify a table without trusting a bare boolean.

```rust
use const_export::{export_verified, replay};

replay(&table, |encoding| encoding == 1).unwrap();
let artifact = export_verified("allow", &table, |encoding| encoding == 1).unwrap();
```

`export_verified` runs that replay itself and emits only when the table matches. A table that disagrees with its predicate is refused.

A replay shows that the table matches the predicate that was packed. It does not show that the predicate matched an oracle. That earlier check belongs to the caller.

After export, you can still evaluate every encoding again with `eval` and compare it with the same predicate that was packed. The battle tests do that for every width from 1 through 8, and they check the two endpoints of a 16-bit table.

## Level 4 — what the artifact is

The artifact is a lookup table. Changing one input bit is one index. The table does not explain why an encoding is allowed. Keep the checked predicate and the check result beside the artifact if a later reader needs that reason.

A header makes the fragment callable. A compiled table is still only as good as the check that produced it. Compiling the C, or including the header, does not replay the predicate.

`checked = true` is trusted by this crate. Passing `true` without running a check produces an artifact. The refusal on `export` only happens when the caller passes `false`. The emitted functions reject an encoding outside the table. They do not wrap the index and they do not read past the byte array.

## For agents

1. Check the predicate first.
2. Pack only the predicate that was checked.
3. Call `export` with `checked` set from the check result, not from a default of true. Or call `export_verified` with the predicate so the crate replays the table itself.
4. Replay every encoding before shipping the artifact.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## Related crates

- [`frozen-guard`](https://crates.io/crates/frozen-guard): does the check this crate asks for
- [`guard-verilog`](https://crates.io/crates/guard-verilog): emits gates instead of a table
- [`clock-step`](https://crates.io/crates/clock-step): holds the answer off after a fault

## License

MIT OR Apache-2.0.
