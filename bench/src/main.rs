// Copyright 2026 The mime-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

fn parse(data: &str) -> mime::Mime {
    mime::parse(data.as_bytes()).unwrap()
}

fn main() {
    times::all();
}
