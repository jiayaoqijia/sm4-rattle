// Copyright 2026 The sm4-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

// The library itself. bench/rust has a thin layer over the Rust crate with the same name.
mod api {
    pub use sm4::Sm4;
}

fn main() {
    times::all();
}
