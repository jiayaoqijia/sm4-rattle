// Copyright 2026 The sm4-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the block cipher. This file also compiles against the Rust crate `sm4`, with which it compares: see README.md.

use crate::api::Sm4;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let key = black_box([0x42u8; 16]);
    time!("new (key expansion)", 1_000_000, {
        black_box(Sm4::new(black_box(&key)));
    });
    let cipher = Sm4::new(&key);
    let mut block = [7u8; 16];
    time!("encrypt_block", 1_000_000, {
        cipher.encrypt_block(black_box(&mut block));
    });
    time!("decrypt_block", 1_000_000, {
        cipher.decrypt_block(black_box(&mut block));
    });
    let mut blocks = vec![[9u8; 16]; 1024];
    time!("encrypt_blocks, 16 KiB", 1_000, {
        cipher.encrypt_blocks(black_box(&mut blocks[..]));
    });
    time!("decrypt_blocks, 16 KiB", 1_000, {
        cipher.decrypt_blocks(black_box(&mut blocks[..]));
    });
}
