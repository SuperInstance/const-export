# const-export

Pack a Boolean function of at most 16 bits into a byte table, then emit a Rust `const` evaluator or a C function.

`export` refuses to emit when the caller passes `checked = false`. The check itself lives in another crate. This crate only records the caller's decision and the table bytes.

The emitted evaluator indexes the table. It does not re-run the original expression.
