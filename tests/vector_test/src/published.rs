// Copyright 2026 The sm4-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The examples of GB/T 32907-2016, appendix A.

use sm4::Sm4;

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let key = [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54, 0x32, 0x10];
    let cipher = Sm4::new(&key);
    let mut wrong = 0;

    // Example 1: the key, encrypted once with itself
    let mut block = key;
    cipher.encrypt_block(&mut block);
    let once = [0x68, 0x1e, 0xdf, 0x34, 0xd2, 0x06, 0x96, 0x5e, 0x86, 0xb3, 0xe9, 0x4f, 0x53, 0x6e, 0x42, 0x46];
    if block != once {
        println!("wrong: example 1");
        wrong += 1;
    }
    cipher.decrypt_block(&mut block);
    if block != key {
        println!("wrong: example 1, decrypted");
        wrong += 1;
    }

    // Example 2: a million times
    for _ in 0..1_000_000 {
        cipher.encrypt_block(&mut block);
    }
    let million = [0x59, 0x52, 0x98, 0xc7, 0xc6, 0xfd, 0x27, 0x1f, 0x04, 0x02, 0xf8, 0x04, 0xc3, 0x3d, 0x3f, 0x66];
    if block != million {
        println!("wrong: example 2");
        wrong += 1;
    }
    for _ in 0..1_000_000 {
        cipher.decrypt_block(&mut block);
    }
    if block != key {
        println!("wrong: example 2, decrypted");
        wrong += 1;
    }
    (wrong, 4)
}
