# Changelog

## 0.1.1

- `TernaryHuffman::build` and `DictionaryCompressor::build_dict` give the same codes every time. They depended on `HashMap` order, so two builds from the same data could not read each other's output.
- Huffman codes are optimal: an absent trit no longer takes the 1-bit code from a present one. Some codes differ from 0.1.0.
- `avg_bits_per_trit` is weighted by frequency (100 zeros: 1.0; 0.1.0 said 1.67).
- `TernarySequence::from_bytes` with a huge count no longer fails with "capacity overflow".
- New: `TernarySequence::try_from_i8`.
