use const_export::{eval, export, export_verified, pack, replay};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn every_width_through_eight_round_trips() {
    for bits in 1..=8u8 {
        let table = pack(bits, |encoding| encoding.count_ones() % 2 == 1).unwrap();
        let vectors = 1u32 << bits;
        for encoding in 0..vectors {
            assert_eq!(
                eval(&table, encoding).unwrap(),
                encoding.count_ones() % 2 == 1,
                "bits {bits} encoding {encoding}"
            );
        }
        assert!(eval(&table, vectors).is_err());
        replay(&table, |encoding| encoding.count_ones() % 2 == 1).unwrap();
        let artifact = export("parity", &table, true).unwrap();
        assert!(artifact.rust.contains("parity"));
        assert!(artifact.rust.contains("Option<bool>"));
        assert!(artifact.c.contains("parity_eval"));
        assert!(artifact.c.contains("return -1"));
        assert!(artifact.header.contains("parity_eval"));
        assert!(artifact.header.contains("#ifndef"));
    }
}

#[test]
fn width_limits_and_bad_names_are_rejected() {
    assert!(pack(0, |_| false).is_err());
    assert!(pack(17, |_| false).is_err());
    let table = pack(1, |_| true).unwrap();
    assert!(export("", &table, true).is_err());
    assert!(export("allow-me", &table, true).is_err());
    assert!(export("allow", &table, false).is_err());
    assert!(export_verified("allow-me", &table, |_| true).is_err());
}

#[test]
fn names_that_rust_or_c_cannot_compile_are_rejected() {
    let table = pack(1, |_| true).unwrap();
    for name in ["1allow", "type", "match", "if", "int", "unsigned"] {
        let export_err = export(name, &table, true).unwrap_err();
        assert!(
            export_err.contains("identifier"),
            "export({name}): {export_err}"
        );
        let verified_err = export_verified(name, &table, |_| true).unwrap_err();
        assert!(
            verified_err.contains("identifier"),
            "export_verified({name}): {verified_err}"
        );
    }

    let allow = export("allow", &table, true).unwrap();
    assert!(allow.rust.contains("pub fn allow"));
    let ok = export("_ok", &table, true).unwrap();
    assert!(ok.rust.contains("pub fn _ok"));
    assert!(export_verified("allow", &table, |_| true).is_ok());
    let verified_ok = export_verified("_ok", &table, |_| true).unwrap();
    compile_ok_artifact(&verified_ok);
}

fn compile_ok_artifact(artifact: &const_export::Artifact) {
    let rustc = compiler_available("rustc");
    let gcc = compiler_available("gcc");
    if !rustc && !gcc {
        return;
    }

    let dir = test_dir("emitted-ok-name");
    let _cleanup = Cleanup(dir.clone());

    if rustc {
        let rust_src = dir.join("_ok.rs");
        let rust_bin = dir.join("_ok_rs");
        fs::write(
            &rust_src,
            format!(
                "{}\nfn main() {{\n    assert_eq!(_ok(0), Some(true));\n    assert_eq!(_ok(1), Some(true));\n    assert_eq!(_ok(2), None);\n}}\n",
                artifact.rust
            ),
        )
        .unwrap();
        let compiled = Command::new("rustc")
            .args(["--edition", "2021", "-o"])
            .arg(&rust_bin)
            .arg(&rust_src)
            .output()
            .unwrap();
        assert!(
            compiled.status.success(),
            "rustc failed: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let run = Command::new(&rust_bin).output().unwrap();
        assert!(run.status.success());
    }

    if gcc {
        let c_src = dir.join("_ok.c");
        let c_bin = dir.join("_ok_c");
        fs::write(
            &c_src,
            format!(
                "#include <stdio.h>\n{}\nint main(void) {{\n    if (_ok_eval(0) != 1) return 1;\n    if (_ok_eval(1) != 1) return 1;\n    if (_ok_eval(2) != -1) return 1;\n    return 0;\n}}\n",
                artifact.c
            ),
        )
        .unwrap();
        let compiled = Command::new("gcc")
            .args(["-std=c11", "-O0", "-o"])
            .arg(&c_bin)
            .arg(&c_src)
            .output()
            .unwrap();
        assert!(
            compiled.status.success(),
            "gcc failed: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let run = Command::new(&c_bin).output().unwrap();
        assert!(run.status.success());
    }
}

fn compiler_available(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[test]
fn sixteen_bit_table_is_exact() {
    let table = pack(16, |encoding| encoding == 0 || encoding == 65535).unwrap();
    assert_eq!(table.bytes.len(), 8192);
    assert!(eval(&table, 0).unwrap());
    assert!(eval(&table, 65535).unwrap());
    assert!(!eval(&table, 1).unwrap());
    assert!(!eval(&table, 65534).unwrap());
}

#[test]
fn verifying_export_refuses_a_table_that_disagrees_with_its_predicate() {
    let table = pack(3, |encoding| encoding & 1 == 1).unwrap();
    let err = export_verified("odd", &table, |encoding| encoding & 1 == 0).unwrap_err();
    assert!(err.contains("mismatch"), "{err}");
    assert!(export("odd", &table, true).is_ok());
}

#[test]
fn matching_table_still_exports() {
    let table = pack(3, |encoding| encoding & 1 == 1).unwrap();
    let artifact = export_verified("odd", &table, |encoding| encoding & 1 == 1).unwrap();
    assert_eq!(artifact.table, table);
    assert!(artifact
        .rust
        .contains("pub fn odd(encoding: u32) -> Option<bool>"));
    assert!(artifact.c.contains("int odd_eval(unsigned encoding)"));
    assert!(artifact.header.contains("int odd_eval(unsigned encoding);"));
}

#[test]
fn header_makes_the_c_fragment_callable() {
    let table = pack(2, |encoding| encoding == 1).unwrap();
    let artifact = export("allow", &table, true).unwrap();
    assert!(artifact.c.contains("allow_eval"));
    assert!(artifact.header.contains("allow_eval"));
    assert!(artifact.header.contains("#ifndef"));
    assert!(export("1allow", &table, true).is_err());
    assert!(export("int", &table, true).is_err());

    if !compiler_available("gcc") {
        return;
    }

    let dir = test_dir("header-callable");
    let _cleanup = Cleanup(dir.clone());
    fs::write(dir.join("allow.h"), &artifact.header).unwrap();
    fs::write(dir.join("allow.c"), &artifact.c).unwrap();
    fs::write(
        dir.join("main.c"),
        "#include \"allow.h\"\n#include \"allow.h\"\n\nint main(void) {\n    if (allow_eval(1) != 1) return 1;\n    if (allow_eval(0) != 0) return 1;\n    if (allow_eval(4) != -1) return 1;\n    return 0;\n}\n",
    )
    .unwrap();

    let c_bin = dir.join("allow_header");
    let compiled = Command::new("gcc")
        .args(["-std=c11", "-Werror", "-O0", "-o"])
        .arg(&c_bin)
        .arg(dir.join("allow.c"))
        .arg(dir.join("main.c"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "gcc -Werror failed: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let run = Command::new(&c_bin).output().unwrap();
    assert!(run.status.success());
}

#[test]
fn emitted_rust_and_c_reject_out_of_range_encodings() {
    let table = pack(2, |encoding| encoding == 1).unwrap();
    let artifact = export_verified("allow", &table, |encoding| encoding == 1).unwrap();
    let dir = test_dir("emitted-range");
    let _cleanup = Cleanup(dir.clone());

    let rust_src = dir.join("allow.rs");
    let rust_bin = dir.join("allow_rs");
    fs::write(
        &rust_src,
        format!(
            "{}\nfn main() {{\n    for encoding in [0u32, 1, 2, 3, 4, u32::MAX] {{\n        match allow(encoding) {{\n            None => println!(\"{{encoding}} none\"),\n            Some(value) => println!(\"{{encoding}} {{value}}\"),\n        }}\n    }}\n}}\n",
            artifact.rust
        ),
    )
    .unwrap();
    let rustc = Command::new("rustc")
        .args(["--edition", "2021", "-o"])
        .arg(&rust_bin)
        .arg(&rust_src)
        .output()
        .unwrap();
    assert!(
        rustc.status.success(),
        "rustc failed: {}",
        String::from_utf8_lossy(&rustc.stderr)
    );
    let rust_run = Command::new(&rust_bin).output().unwrap();
    assert!(rust_run.status.success());
    let rust_out = String::from_utf8(rust_run.stdout).unwrap();
    assert_eq!(
        rust_out,
        "0 false\n1 true\n2 false\n3 false\n4 none\n4294967295 none\n"
    );

    let c_src = dir.join("allow.c");
    let c_bin = dir.join("allow_c");
    fs::write(
        &c_src,
        format!(
            "#include <stdio.h>\n{}\nint main(void) {{\n    unsigned encodings[] = {{0u, 1u, 2u, 3u, 4u, 4294967295u}};\n    for (unsigned i = 0; i < 6; i++) {{\n        printf(\"%u %d\\n\", encodings[i], allow_eval(encodings[i]));\n    }}\n    return 0;\n}}\n",
            artifact.c
        ),
    )
    .unwrap();
    let gcc = Command::new("gcc")
        .args(["-std=c11", "-O0", "-o"])
        .arg(&c_bin)
        .arg(&c_src)
        .output()
        .unwrap();
    assert!(
        gcc.status.success(),
        "gcc failed: {}",
        String::from_utf8_lossy(&gcc.stderr)
    );
    let c_run = Command::new(&c_bin).output().unwrap();
    assert!(c_run.status.success());
    let c_out = String::from_utf8(c_run.stdout).unwrap();
    assert_eq!(c_out, "0 0\n1 1\n2 0\n3 0\n4 -1\n4294967295 -1\n");
}

fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
