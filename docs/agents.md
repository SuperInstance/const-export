# const-export agent contract

## Call

- `pack(bits, predicate) -> Result<Table, String>`
- `eval(&table, encoding) -> Result<bool, String>`
- `replay(&table, predicate) -> Result<(), String>`
- `export(name, &table, checked) -> Result<Artifact, String>`
- `export_verified(name, &table, predicate) -> Result<Artifact, String>`

## Emitted signatures

- Rust: `pub fn name(encoding: u32) -> Option<bool>`
- C: `int name_eval(unsigned encoding)`

`None` and `-1` mean the encoding is outside the table. `Some(true)` and `1` are true. `Some(false)` and `0` are false.

## Success

`Artifact` contains the same table plus Rust source and C source.

## Failure

| Result | Meaning |
|---|---|
| `pack` error | width outside `1..=16` |
| `eval` error | encoding outside the table |
| `replay` error | first encoding where the table disagrees with the predicate |
| `export` error | `checked` is false, or the name is not a simple identifier |
| `export_verified` error | the table disagrees with the predicate, or the name is not a simple identifier |

## Invariants

- Table bit order matches encoding order: encoding 0 is bit 0 of byte 0.
- `export` does not verify `checked`. The flag stays a caller statement.
- `export_verified` replays the table against the predicate and refuses a mismatch.
- Emitted Rust and C reject an encoding outside the table. They do not wrap the index.
- Replay with `replay` or `eval` before treating the artifact as equivalent to the predicate.

## Out of scope

Running the oracle, compiling C, and flashing a device.
