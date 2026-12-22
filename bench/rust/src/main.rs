// Copyright 2026 The sm4-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../../tests/oracle/src/api.rs"]
mod api;
#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
}
