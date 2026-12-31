use const_export::{eval, export, pack};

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
        let artifact = export("parity", &table, true).unwrap();
        assert!(artifact.rust.contains("parity"));
        assert!(artifact.c.contains("parity_eval"));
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
