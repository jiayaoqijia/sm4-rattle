// Copyright 2026 The sm4-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The Rust crate, with the interface of this library: arrays of 16 bytes for keys and blocks.

use sm4::cipher::{BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};

#[derive(Clone)]
pub struct Sm4(sm4::Sm4);

impl std::fmt::Debug for Sm4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl Sm4 {
    pub fn new(key: &[u8; 16]) -> Sm4 {
        Sm4(sm4::Sm4::new(&(*key).into()))
    }

    pub fn new_from_slice(key: &[u8]) -> Result<Sm4, ()> {
        sm4::Sm4::new_from_slice(key).map(Sm4).map_err(|_| ())
    }

    pub fn encrypt_block(&self, block: &mut [u8; 16]) {
        let mut b = (*block).into();
        self.0.encrypt_block(&mut b);
        block.copy_from_slice(&b);
    }

    pub fn decrypt_block(&self, block: &mut [u8; 16]) {
        let mut b = (*block).into();
        self.0.decrypt_block(&mut b);
        block.copy_from_slice(&b);
    }

    pub fn encrypt_block_b2b(&self, input: &[u8; 16], output: &mut [u8; 16]) {
        let mut b = (*output).into();
        self.0.encrypt_block_b2b(&(*input).into(), &mut b);
        output.copy_from_slice(&b);
    }

    pub fn decrypt_block_b2b(&self, input: &[u8; 16], output: &mut [u8; 16]) {
        let mut b = (*output).into();
        self.0.decrypt_block_b2b(&(*input).into(), &mut b);
        output.copy_from_slice(&b);
    }

    pub fn encrypt_blocks(&self, blocks: &mut [[u8; 16]]) {
        self.0.encrypt_blocks(sm4::cipher::Array::cast_slice_from_core_mut(blocks));
    }

    pub fn decrypt_blocks(&self, blocks: &mut [[u8; 16]]) {
        self.0.decrypt_blocks(sm4::cipher::Array::cast_slice_from_core_mut(blocks));
    }
}
