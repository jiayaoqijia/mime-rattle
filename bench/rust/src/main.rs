// Copyright 2026 The mime-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

fn parse(data: &str) -> mime::Mime {
    data.parse::<mime::Mime>().unwrap()
}

fn main() {
    times::all();
}
