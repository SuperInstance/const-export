# const-export agent contract

## Call

- `pack(bits, predicate) -> Result<Table, String>`
- `eval(&table, encoding) -> Result<bool, String>`
- `export(name, &table, checked) -> Result<Artifact, String>`

## Success

`Artifact` contains the same table plus Rust source and C source.

## Failure

| Result | Meaning |
|---|---|
| `pack` error | width outside `1..=16` |
| `eval` error | encoding outside the table |
| `export` error | `checked` is false, or the name is not a simple identifier |

## Invariants

- Table bit order matches encoding order: encoding 0 is bit 0 of byte 0.
- `export` does not verify `checked`.
- Replay with `eval` before treating the artifact as equivalent to the predicate.

## Out of scope

Running the oracle, compiling C, and flashing a device.
