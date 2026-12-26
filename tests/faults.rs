use ternary_compression::*;

fn all_sequences(max_len: u32) -> Vec<TernarySequence> {
    let mut out = Vec::new();
    for len in 0..=max_len {
        for mut n in 0..3u32.pow(len) {
            let mut v = Vec::new();
            for _ in 0..len {
                v.push((n % 3) as i8 - 1);
                n /= 3;
            }
            out.push(TernarySequence::from_i8(&v));
        }
    }
    out
}

/// A decoder that builds its own tables from the same data must agree.
#[test]
fn huffman_codes_do_not_change_between_builds() {
    for s in all_sequences(6) {
        let first = TernaryHuffman::build(&s);
        for _ in 0..20 {
            assert_eq!(TernaryHuffman::build(&s).codes(), first.codes(), "{s:?}");
        }
    }
}

#[test]
fn dictionary_codes_do_not_change_between_builds() {
    let s = TernarySequence::from_i8(&[1, 1, -1, 0, 1, 1, -1, 0, -1, -1, 0, 0, -1, -1, 0, 0]);
    let build = || {
        let mut c = DictionaryCompressor::new(2, 4);
        c.build_dict(&s);
        c
    };
    let encoded = build().encode(&s);
    for _ in 0..50 {
        assert_eq!(build().decode(&encoded).trits(), s.trits());
    }
}

/// Three symbols have only the code lengths 1, 2, 2: try all three choices.
#[test]
fn huffman_is_optimal_on_every_short_sequence() {
    for s in all_sequences(7).iter().filter(|s| !s.is_empty()) {
        let count = |t| s.trits().iter().filter(|&&x| x == t).count();
        let best = [Trit::Neg, Trit::Zero, Trit::Pos]
            .map(|t| 2 * s.len() - count(t))
            .into_iter()
            .min()
            .unwrap();
        let h = TernaryHuffman::build(s);
        assert_eq!(h.encode(s).len(), best, "{s:?}");
        assert!((h.avg_bits_per_trit() - best as f64 / s.len() as f64).abs() < 1e-12);
        assert_eq!(h.decode(&h.encode(s)).trits(), s.trits());
    }
}

#[test]
fn a_huge_trit_count_does_not_allocate_up_front() {
    assert_eq!(TernarySequence::from_bytes(&[0], usize::MAX).len(), 5);
}
