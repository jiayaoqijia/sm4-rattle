# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## sm3-rattle and sha1-rattle

By the same author, under the GNU General Public License, version 3. The layout of this repository, its tests, its
benchmark and its pages follow [sm3-rattle](https://github.com/jiayaoqijia/sm3-rattle) and
[sha1-rattle](https://github.com/jiayaoqijia/sha1-rattle), and these files are adapted from them, with their copyright
lines:

| Files | Follow |
|:--|:--|
| `sm4/proofs/Words.antt` | The lemmas on turning words and reading them from bytes, in `sm3/proofs/Rounds.antt` |
| `tests/vector_test/src/bytes.rs`, `tests/vector_test/src/main.rs`, `tests/oracle/src/main.rs` | The random messages and the format of the test file |
| `bench/src/times.rs`, the pages | The benchmark and the layout of the pages |

## The Rust crate `sm4`

By the RustCrypto developers, under the [MIT](licenses/sm4/LICENSE-MIT) or
[Apache-2.0](licenses/sm4/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `sm4/src/cipher.rt` | The names and signatures of `Sm4`, and of the traits `KeyInit`, `BlockCipherEncrypt` and `BlockCipherDecrypt` of the crate `cipher` 0.5, made into methods; the text of `Debug` |
| `sm4/src/words.rt` | The shape of the round function |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Standards

`sm4/specs/Gbt.antt` was written from GB/T 32907-2016, which is the same cipher as GM/T 0002-2012 and ISO/IEC
18033-3:2010/Amd 1:2021. `tests/vector_test/src/published.rs` has the two examples of its appendix A. The S-box, FK and
CK are the standard's.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
