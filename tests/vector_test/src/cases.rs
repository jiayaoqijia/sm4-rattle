// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sm4-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The bytes of one line of the test file, one after the other. tests/oracle compiles this file too, against the Rust
// crate, so both programs make the same calls. `api` is this library there, and a thin layer over the crate here.

use crate::api::Sm4;
use crate::bytes;

pub fn digests(kind: u8, pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    match kind {
        b'e' => blocks(pattern, seed, len),
        _ => keys(pattern, seed, len),
    }
}

fn key_of(pattern: u64, seed: u64) -> [u8; 16] {
    let mut key = [0u8; 16];
    key.copy_from_slice(&bytes::bytes(pattern, seed ^ 0x5bd1e995, 16));
    key
}

/// `len` blocks under one key, each way
fn blocks(pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let cipher = Sm4::new(&key_of(pattern, seed));
    let data = bytes::bytes(pattern, seed, 16 * len);
    let mut all: Vec<[u8; 16]> = Vec::new();
    for chunk in data.chunks_exact(16) {
        let mut block = [0u8; 16];
        block.copy_from_slice(chunk);
        all.push(block);
    }
    let mut out: Vec<u8> = Vec::new();
    for block in &all {
        let mut one = *block;
        cipher.encrypt_block(&mut one);
        out.extend_from_slice(&one);
        let mut two = [0u8; 16];
        cipher.decrypt_block_b2b(block, &mut two);
        out.extend_from_slice(&two);
        cipher.decrypt_block(&mut one);
        out.push((one == *block) as u8);
    }
    let mut many = all.clone();
    cipher.encrypt_blocks(&mut many);
    for block in &many {
        out.extend_from_slice(block);
    }
    let copy = cipher.clone();
    copy.decrypt_blocks(&mut many);
    out.push((many == all) as u8);
    let mut three = [0u8; 16];
    if let Some(first) = all.first() {
        copy.encrypt_block_b2b(first, &mut three);
    }
    out.extend_from_slice(&three);
    out.extend_from_slice(format!("{:?}", copy).as_bytes());
    out
}

/// A key of `len` bytes, which is only right for 16
fn keys(pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let key = bytes::bytes(pattern, seed, len);
    let mut out: Vec<u8> = Vec::new();
    match Sm4::new_from_slice(&key) {
        Ok(cipher) => {
            let mut block = [7u8; 16];
            cipher.encrypt_block(&mut block);
            out.push(1);
            out.extend_from_slice(&block);
        }
        Err(_) => out.push(0),
    }
    out
}
