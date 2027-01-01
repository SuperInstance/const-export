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
- C header: include guard and `int name_eval(unsigned encoding);`

`None` and `-1` mean the encoding is outside the table. `Some(true)` and `1` are true. `Some(false)` and `0` are false.

The C fragment stays the table and the function body. The header makes that fragment callable from another translation unit. The C code uses `unsigned`, so the header does not include `stdint.h`.

## Success

`Artifact` contains the same table plus Rust source, C source, and the C header. Callers that read `.c` still receive the fragment.

## Failure

| Result | Meaning |
|---|---|
| `pack` error | width outside `1..=16` |
| `eval` error | encoding outside the table |
| `replay` error | first encoding where the table disagrees with the predicate |
| `export` error | `checked` is false, or the name is not a simple identifier |
| `export_verified` error | the table disagrees with the predicate, or the name is not a simple identifier |

A simple identifier starts with an ASCII letter or `_`. Later characters are ASCII letters, digits, or `_`. Rust keywords and C keywords are refused, including `type`, `match`, `if`, `int`, and `unsigned`. `export` and `export_verified` apply the same name check. `allow` and `_ok` are accepted.

## Invariants

- Table bit order matches encoding order: encoding 0 is bit 0 of byte 0.
- `export` does not verify `checked`. The flag stays a caller statement.
- `export_verified` replays the table against the predicate and refuses a mismatch.
- Emitted Rust and C reject an encoding outside the table. They do not wrap the index.
- A name must start with an ASCII letter or `_` and must not be a Rust or C keyword.
- A header makes the fragment callable. A compiled table is still only as good as the check that produced it.
- Replay with `replay` or `eval` before treating the artifact as equivalent to the predicate.

## Out of scope

Running the oracle, compiling C, and flashing a device. The crate emits the header text. The caller writes the files and compiles them.

## Does not prove

A replay does not prove that the predicate matched an oracle. A compiled table is only as good as the check that produced it. Compiling the C, or including the header, does not replay the predicate.
