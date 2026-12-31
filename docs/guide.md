# const-export guide

## Packing

`pack` walks every encoding from `0` to `2^bits - 1`. If the predicate is true, it sets one bit in the byte vector. `eval` reads that bit back. The two functions are inverses for every in-range encoding.

An encoding at or above `2^bits` is an error. The table does not wrap.

## Why the check flag exists

A table is easy to ship and hard to read. The flag makes the caller say whether a check happened. The crate cannot see the check. Documentation and the agent contract both say to pass the real result.

`export(name, table, checked)` still takes that flag. `checked` stays a caller statement. The function does not replay the table.

## Verifying export

`replay(table, predicate)` evaluates every encoding and returns the first mismatch. `export_verified(name, table, predicate)` calls `replay` and emits only when every encoding matches. A table that disagrees with its predicate is refused. A matching table still exports.

Use `export_verified` when the caller wants the crate to check the table. Use `export` when the caller is stating that a check already passed.

## Names

`export` and `export_verified` use the same name check. The first character must be an ASCII letter or `_`. Later characters may also be ASCII digits. A name that starts with a digit, such as `1allow`, is refused.

The checker also refuses Rust keywords that cannot be function names and C keywords that cannot appear as `int {name}_eval` or `static const unsigned char {name}`. That set includes `type`, `match`, `if`, `int`, and `unsigned`. `allow` and `_ok` pass the check.

A refused name returns the identifier error and emits nothing.

## Emitted code

The Rust function is `name(encoding: u32) -> Option<bool>`. `None` means the encoding is out of range. `Some(true)` and `Some(false)` are the table values.

The C function is `int name_eval(unsigned encoding)`. It returns `1` for true, `0` for false, and `-1` for an out-of-range encoding.

The C fragment is the table and the function body. It has no header, include guard, or prototype. `artifact.header` supplies the include guard and the declaration `int name_eval(unsigned encoding);`. A header makes the fragment callable: a second `.c` file includes the header, the fragment is compiled on its own, and the two objects are linked. The emitted C uses `unsigned` and `unsigned char`, so the header does not include `stdint.h`. Callers that paste `artifact.c` into one file can keep doing that.

Both functions reject an encoding outside the table. They do not wrap the index and they do not read past the byte array.

A header makes the fragment callable. A compiled table is still only as good as the check that produced it.

## Size

| Width | Encodings | Table bytes |
|---|---|---|
| 4 | 16 | 2 |
| 8 | 256 | 32 |
| 16 | 65536 | 8192 |

The emitted source is larger than the table because it includes the evaluator.
