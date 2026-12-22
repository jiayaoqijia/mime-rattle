// Copyright 2026 The mime-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn measure(data: &str) {
    let mut best = u64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..100000 {
            black_box(crate::parse(black_box(data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} bytes, {} ns per 1000 parses", data.len(), best / 100);
}

pub fn all() {
    measure("text/plain");
    measure("Application/Problem+JSON");
    measure("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet");
}
