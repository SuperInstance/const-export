# const-export guide

## Packing

`pack` walks every encoding from `0` to `2^bits - 1`. If the predicate is true, it sets one bit in the byte vector. `eval` reads that bit back. The two functions are inverses for every in-range encoding.

An encoding at or above `2^bits` is an error. The table does not wrap.

## Why the check flag exists

A table is easy to ship and hard to read. The flag makes the caller say whether a check happened. The crate cannot see the check. Documentation and the agent contract both say to pass the real result.

## Emitted code

The Rust function trusts the caller to pass an encoding that fits the table. The battle tests stay inside the width. A host that forwards an external integer should reject an out-of-range value before calling the emitted function.

## Size

| Width | Encodings | Table bytes |
|---|---|---|
| 4 | 16 | 2 |
| 8 | 256 | 32 |
| 16 | 65536 | 8192 |

The emitted source is larger than the table because it includes the evaluator.
