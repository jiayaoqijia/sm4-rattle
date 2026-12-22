// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sm4-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `sm4` 0.6.0 gives.
//!
//! A line is `KIND PATTERN SEED LENGTH` in base 10, and then the bytes of `cases.rs` in hexadecimal. PATTERN, SEED and
//! LENGTH name the message and its pieces (`bytes.rs`). The kinds are:
//!
//! - `e`: LENGTH blocks under one key: each encrypted and decrypted, and all at once
//! - `k`: a key of LENGTH bytes, which is only one for 16

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;
mod api;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261220 };

    for len in 0..=40 {
        for pattern in 0..5 {
            for _ in 0..4 {
                for kind in [b'e', b'k'] {
                    let seed = random.next();
                    write!(out, "{} {pattern} {seed} {len} ", kind as char).unwrap();
                    for byte in cases::digests(kind, pattern, seed, len) {
                        write!(out, "{byte:02x}").unwrap();
                    }
                    writeln!(out).unwrap();
                }
            }
        }
    }
    for _ in 0..2000 {
        let len = (random.next() % 600) as usize;
        let pattern = random.next() % 5;
        let seed = random.next();
        write!(out, "e {pattern} {seed} {len} ").unwrap();
        for byte in cases::digests(b'e', pattern, seed, len) {
            write!(out, "{byte:02x}").unwrap();
        }
        writeln!(out).unwrap();
    }
}
