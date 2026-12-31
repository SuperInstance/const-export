# const-export

`const-export` packs a Boolean function into a byte table and emits a small Rust or C evaluator. The emitted code indexes the table. It does not contain the original expression.

Export is refused unless the caller passes `checked = true`. This crate does not run the check. `frozen-guard` is the usual checker. The Boolean you pass here is the caller's statement that the check passed.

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
```

The Rust artifact defines a `const` byte array and a function `allow(encoding) -> bool`. The C artifact defines a byte array and `allow_eval`. The name must be a non-empty identifier of ASCII letters, digits, or `_`.

`export("allow", &table, false)` returns an error and emits nothing.

## Level 3 — replay the table

After export, evaluate every encoding again with `eval` and compare it with the same predicate that was packed. The battle tests do that for every width from 1 through 8, and they check the two endpoints of a 16-bit table.

A replay shows that the table matches the predicate that was packed. It does not show that the predicate matched an oracle. That earlier check belongs to the caller.

## Level 4 — what the artifact is

The artifact is a lookup table. Changing one input bit is one index. The table does not explain why an encoding is allowed. Keep the checked predicate and the check result beside the artifact if a later reader needs that reason.

`checked = true` is trusted by this crate. Passing `true` without running a check produces an artifact. The refusal only happens when the caller passes `false`.

## For agents

1. Check the predicate first.
2. Pack only the predicate that was checked.
3. Call `export` with `checked` set from the check result, not from a default of true.
4. Replay every encoding before shipping the artifact.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
