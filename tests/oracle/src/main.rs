// Copyright 2026 The mime-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Compare the selected grammar to the pinned Rust parser. Keep Rust acceptances
//! outside the profile and inputs outside Rust's string domain separate.
use mime::Mime;
use std::io::{BufWriter, Write};

fn component(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.iter().all(|b|
        b.is_ascii_alphanumeric() || b"!#$%&'*-.^_`|~".contains(b))
}

fn profile(input: &[u8]) -> bool {
    let Some(i) = input.iter().position(|&b| b == b'/') else { return false };
    let rest = &input[i + 1..];
    component(&input[..i]) && match rest.iter().position(|&b| b == b'+') {
        None => component(rest),
        Some(j) => component(&rest[..j]) && component(&rest[j + 1..]),
    }
}

fn field(w: &mut impl Write, bytes: &[u8]) {
    w.write_all(&u32::try_from(bytes.len()).unwrap().to_be_bytes()).unwrap();
    w.write_all(bytes).unwrap();
}

fn main() {
    let f = std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();
    let mut w = BufWriter::new(f);
    let mut counts = [0usize; 4];
    let mut emit = |input: &[u8]| {
        let inside = profile(input);
        field(&mut w, input);
        let parsed = std::str::from_utf8(input).map(str::parse::<Mime>);
        let code = match parsed {
            Ok(Ok(ref m)) if inside => {
                assert_eq!(input.to_ascii_lowercase(), m.essence_str().as_bytes());
                1
            }
            Ok(Ok(_)) => 2,
            Ok(Err(_)) => 0,
            Err(_) => 3,
        };
        assert_eq!(inside, code == 1, "{input:?}");
        counts[code] += 1;
        w.write_all(&[code as u8]).unwrap();
        if code == 1 {
            let m = parsed.unwrap().unwrap();
            field(&mut w, m.type_().as_str().as_bytes());
            field(&mut w, m.subtype().as_str().as_bytes());
            field(&mut w, m.suffix().map_or("", |x| x.as_str()).as_bytes());
            field(&mut w, m.essence_str().as_bytes());
        }
    };
    for s in ["", "/", "/X", "T/", "*/*", "T/*", "*/S", "a/b", "text/plain", "a/+b",
        "a/b+", "a/b+c+d", "t+t/s", "t//s", " T/S", "T/S ", "a/b;c=d", "a/b;",
        "text/plain; charset=utf-8", "text/plain; foo=\"one two\"", "a/b,c/d", "ü/ò",
        "T/S+X\r\n", "a/b\0", "APPLICATION/VND.API+JSON", "image/svg+xml"] {
        emit(s.as_bytes());
    }
    for s in ["Text/PLAIN", "Application/Problem+JSON"] {
        for i in 0..s.len() { emit(&s.as_bytes()[..i]); }
        for i in 0..s.len() {
            let mut v = s.as_bytes().to_vec();
            for b in 0..=255 {
                v[i] = b;
                emit(&v);
            }
        }
    }
    for a in 0..=255 {
        for b in 0..=255 {
            emit(&[a, b'/', b]);
            emit(&[b'X', b'/', a, b'+', b]);
        }
    }
    // Exercise every pair of component lengths from 1 to 128 with different
    // casing, punctuation and optional suffixes. Use a fixed stream.
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&'*-.^_`|~";
    let mut seed = 42u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        alphabet[((seed >> 8) as usize) % alphabet.len()]
    };
    for top in 1..=128 {
        for sub in 1..=128 {
            for suffix in [0, 1, 4, 12] {
                let mut value: Vec<u8> = (0..top).map(|_| next()).collect();
                value.push(b'/');
                value.extend((0..sub).map(|_| next()));
                if suffix != 0 {
                    value.push(b'+');
                    value.extend((0..suffix).map(|_| next()));
                }
                emit(&value);
            }
        }
    }
    for n in [1, 15, 16, 31, 32, 127, 128, 255, 256, 4096, 65536] {
        let long = "Az".repeat(n);
        emit(format!("{long}/{long}+{long}").as_bytes());
        emit(format!("x/{long}!").as_bytes());
        emit(format!("x/{long} ").as_bytes());
    }
    w.flush().unwrap();
    println!("Rust rejected {}, accepted in profile {}, accepted outside {}, non-UTF8 {}",
        counts[0], counts[1], counts[2], counts[3]);
}
