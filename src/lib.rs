//! Pack a Boolean table and emit a small evaluator.
//!
//! `export` is refused unless the caller marks the table as checked.
//! That flag is a caller statement. This crate does not run the check.
//! `export_verified` replays the table against a predicate and emits only
//! when every encoding matches.
//!
//! ```
//! use const_export::{eval, export, export_verified, pack, replay};
//!
//! let table = pack(2, |encoding| encoding == 1).unwrap();
//! assert!(eval(&table, 1).unwrap());
//! assert!(export("allow", &table, false).is_err());
//! assert!(export("allow", &table, true).is_ok());
//! assert!(replay(&table, |encoding| encoding == 1).is_ok());
//! assert!(export_verified("allow", &table, |encoding| encoding == 1).is_ok());
//! ```

#![forbid(unsafe_code)]

/// A packed truth table. Bit `i` of the function is stored in byte `i/8`, bit `i%8`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub bits: u8,
    pub bytes: Vec<u8>,
}

/// Emitted artifact.
///
/// `c` is the C fragment: a static table and the eval function body.
/// `header` declares that eval function so another translation unit can call it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artifact {
    pub table: Table,
    pub rust: String,
    pub c: String,
    pub header: String,
}

/// Build a table by evaluating `predicate` on every encoding.
pub fn pack(bits: u8, predicate: impl Fn(u32) -> bool) -> Result<Table, String> {
    if bits == 0 || bits > 16 {
        return Err("bits must be in 1..=16".into());
    }
    let vectors = 1usize << bits;
    let mut bytes = vec![0u8; vectors.div_ceil(8)];
    for encoding in 0..vectors {
        if predicate(encoding as u32) {
            bytes[encoding / 8] |= 1 << (encoding % 8);
        }
    }
    Ok(Table { bits, bytes })
}

/// Evaluate a packed table.
pub fn eval(table: &Table, encoding: u32) -> Result<bool, String> {
    check_table_shape(table)?;
    let vectors = 1u32 << table.bits;
    if encoding >= vectors {
        return Err("encoding out of range".into());
    }
    Ok(bit_at(table, encoding))
}

/// Replay every encoding of `table` against `predicate`.
///
/// Returns `Ok(())` when the table matches on every encoding.
/// On the first disagreement, returns an error that names that encoding.
pub fn replay(table: &Table, predicate: impl Fn(u32) -> bool) -> Result<(), String> {
    check_table_shape(table)?;
    let vectors = 1u32 << table.bits;
    for encoding in 0..vectors {
        let packed = bit_at(table, encoding);
        let expected = predicate(encoding);
        if packed != expected {
            return Err(format!(
                "mismatch at encoding {encoding}: table is {packed}, predicate is {expected}"
            ));
        }
    }
    Ok(())
}

/// Emit Rust, C, and a C header only when `checked` is true.
///
/// `checked` is a caller statement. This function does not replay the table.
pub fn export(name: &str, table: &Table, checked: bool) -> Result<Artifact, String> {
    if !checked {
        return Err("refusing export: table is not checked".into());
    }
    emit(name, table)
}

/// Emit Rust, C, and a C header only when `table` matches `predicate` on every encoding.
///
/// This path runs [`replay`] itself. A mismatch refuses the export.
pub fn export_verified(
    name: &str,
    table: &Table,
    predicate: impl Fn(u32) -> bool,
) -> Result<Artifact, String> {
    check_name(name)?;
    replay(table, predicate)?;
    emit(name, table)
}

fn emit(name: &str, table: &Table) -> Result<Artifact, String> {
    check_name(name)?;
    check_table_shape(table)?;
    Ok(Artifact {
        rust: rust_source(name, table),
        c: c_source(name, table),
        header: c_header(name),
        table: table.clone(),
    })
}

fn check_name(name: &str) -> Result<(), String> {
    let mut bytes = name.bytes();
    let Some(first) = bytes.next() else {
        return Err("name must be a simple identifier".into());
    };
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return Err("name must be a simple identifier".into());
    }
    if !bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err("name must be a simple identifier".into());
    }
    if is_reserved_name(name) {
        return Err("name must be a simple identifier".into());
    }
    Ok(())
}

/// Rust keywords that cannot be function names, and C keywords that cannot
/// appear as `int {name}_eval` or `static const unsigned char {name}`.
fn is_reserved_name(name: &str) -> bool {
    const RESERVED: &[&str] = &[
        // Rust strict and reserved keywords.
        "Self",
        "abstract",
        "as",
        "async",
        "await",
        "become",
        "box",
        "break",
        "const",
        "continue",
        "crate",
        "do",
        "dyn",
        "else",
        "enum",
        "extern",
        "false",
        "final",
        "fn",
        "for",
        "gen",
        "if",
        "impl",
        "in",
        "let",
        "loop",
        "macro",
        "match",
        "mod",
        "move",
        "mut",
        "override",
        "priv",
        "pub",
        "ref",
        "return",
        "self",
        "static",
        "struct",
        "super",
        "trait",
        "true",
        "try",
        "type",
        "typeof",
        "unsafe",
        "unsized",
        "use",
        "virtual",
        "where",
        "while",
        "yield",
        // C keywords, including C11, C23, and gcc `asm`.
        "_Alignas",
        "_Alignof",
        "_Atomic",
        "_BitInt",
        "_Bool",
        "_Complex",
        "_Decimal128",
        "_Decimal32",
        "_Decimal64",
        "_Generic",
        "_Imaginary",
        "_Noreturn",
        "_Static_assert",
        "_Thread_local",
        "alignas",
        "alignof",
        "asm",
        "auto",
        "bool",
        "case",
        "char",
        "constexpr",
        "default",
        "double",
        "float",
        "goto",
        "inline",
        "int",
        "long",
        "nullptr",
        "register",
        "restrict",
        "short",
        "signed",
        "sizeof",
        "static_assert",
        "switch",
        "thread_local",
        "typedef",
        "typeof_unqual",
        "union",
        "unsigned",
        "void",
        "volatile",
    ];
    RESERVED.contains(&name)
}

fn check_table_shape(table: &Table) -> Result<(), String> {
    if table.bits == 0 || table.bits > 16 {
        return Err("bits must be in 1..=16".into());
    }
    let vectors = 1usize << table.bits;
    let expected = vectors.div_ceil(8);
    if table.bytes.len() != expected {
        return Err("table byte length does not match bits".into());
    }
    Ok(())
}

fn bit_at(table: &Table, encoding: u32) -> bool {
    let index = encoding as usize;
    table.bytes[index / 8] & (1 << (index % 8)) != 0
}

fn rust_source(name: &str, table: &Table) -> String {
    let mut body = String::new();
    body.push_str(&format!(
        "pub const {}_BITS: u8 = {};\n",
        name.to_ascii_uppercase(),
        table.bits
    ));
    body.push_str(&format!(
        "pub const {}: [u8; {}] = [",
        name.to_ascii_uppercase(),
        table.bytes.len()
    ));
    for (i, byte) in table.bytes.iter().enumerate() {
        if i > 0 {
            body.push_str(", ");
        }
        body.push_str(&format!("0x{byte:02x}"));
    }
    body.push_str("];\n");
    body.push_str(&format!(
        "pub fn {name}(encoding: u32) -> Option<bool> {{\n    if encoding >= (1u32 << {upper}_BITS) {{\n        return None;\n    }}\n    let shift = encoding % 8;\n    let byte = {upper}[(encoding / 8) as usize];\n    Some((byte >> shift) & 1 == 1)\n}}\n",
        upper = name.to_ascii_uppercase()
    ));
    body
}

fn c_source(name: &str, table: &Table) -> String {
    let mut body = String::new();
    body.push_str(&format!(
        "static const unsigned {name}_bits = {};\n",
        table.bits
    ));
    body.push_str(&format!(
        "static const unsigned char {name}[{}] = {{",
        table.bytes.len()
    ));
    for (i, byte) in table.bytes.iter().enumerate() {
        if i > 0 {
            body.push_str(", ");
        }
        body.push_str(&format!("0x{byte:02x}"));
    }
    body.push_str("};\n");
    body.push_str(&format!(
        "int {name}_eval(unsigned encoding) {{\n    if (encoding >= (1u << {name}_bits)) {{\n        return -1;\n    }}\n    return ({name}[encoding / 8] >> (encoding % 8)) & 1;\n}}\n"
    ));
    body
}

/// Header for the C fragment. The fragment uses `unsigned`, so this header
/// does not include `stdint.h`.
fn c_header(name: &str) -> String {
    let guard = include_guard(name);
    format!(
        "#ifndef {guard}\n#define {guard}\n\nint {name}_eval(unsigned encoding);\n\n#endif /* {guard} */\n"
    )
}

/// Include guard that stays a C identifier even when `name` starts with `_`.
fn include_guard(name: &str) -> String {
    let leading = name.bytes().take_while(|&b| b == b'_').count();
    let rest = name[leading..].to_ascii_uppercase();
    if leading == 0 {
        format!("CONST_EXPORT_{rest}_H")
    } else if rest.is_empty() {
        format!("CONST_EXPORT_{leading}UNDERSCORE_H")
    } else {
        format!("CONST_EXPORT_{leading}UNDERSCORE_{rest}_H")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_table_matches_predicate() {
        let table = pack(4, |encoding| {
            encoding & 0b0111 == 0b0111 && encoding & 0b1000 == 0
        })
        .unwrap();
        for encoding in 0..16 {
            let expect = encoding & 0b0111 == 0b0111 && encoding & 0b1000 == 0;
            assert_eq!(eval(&table, encoding).unwrap(), expect);
        }
        assert_eq!(table.bytes.len(), 2);
    }

    #[test]
    fn unchecked_table_is_not_exported() {
        let table = pack(2, |_| true).unwrap();
        let err = export("allow", &table, false).unwrap_err();
        assert!(err.contains("not checked"));
    }

    #[test]
    fn replay_reports_the_first_mismatch() {
        let table = pack(3, |encoding| encoding == 1).unwrap();
        replay(&table, |encoding| encoding == 1).unwrap();
        let err = replay(&table, |encoding| encoding == 2).unwrap_err();
        assert!(err.contains("encoding 1"), "{err}");
    }

    #[test]
    fn verifying_export_refuses_a_disagreeing_table() {
        let table = pack(2, |encoding| encoding == 1).unwrap();
        let err = export_verified("allow", &table, |encoding| encoding == 2).unwrap_err();
        assert!(err.contains("mismatch"), "{err}");
    }

    #[test]
    fn verifying_export_emits_a_matching_table() {
        let table = pack(2, |encoding| encoding == 1).unwrap();
        let artifact = export_verified("allow", &table, |encoding| encoding == 1).unwrap();
        assert!(artifact.rust.contains("Option<bool>"));
        assert!(artifact.c.contains("return -1"));
        assert!(artifact.header.contains("allow_eval"));
        assert!(artifact.header.contains("#ifndef"));
        assert!(artifact.header.contains("#define"));
    }

    #[test]
    fn header_declares_allow_eval_with_an_include_guard() {
        let table = pack(2, |encoding| encoding == 1).unwrap();
        let artifact = export("allow", &table, true).unwrap();
        assert!(artifact.c.contains("allow_eval"));
        assert!(artifact
            .header
            .contains("int allow_eval(unsigned encoding);"));
        assert!(artifact.header.contains("#ifndef CONST_EXPORT_ALLOW_H"));
        assert!(artifact.header.contains("#define CONST_EXPORT_ALLOW_H"));
        assert!(!artifact.header.contains("stdint.h"));
        assert_eq!(artifact.table, table);
    }
}
