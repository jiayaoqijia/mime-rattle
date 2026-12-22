// Copyright 2026 The mime-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

fn field<'a>(data: &'a [u8], pos: &mut usize) -> &'a [u8] {
    let i = *pos;
    let n = u32::from_be_bytes([data[i], data[i+1], data[i+2], data[i+3]]) as usize;
    *pos += 4 + n;
    &data[i + 4..*pos]
}

fn main() {
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut pos = 0;
    let mut passed = 0;
    while pos < data.len() {
        let input = field(&data, &mut pos);
        let code = data[pos];
        pos += 1;
        assert!(code <= 3);
        let parsed = mime::parse(input);
        assert!(parsed.is_some() == (code == 1));
        if let Some(m) = parsed {
            let top = field(&data, &mut pos);
            let sub = field(&data, &mut pos);
            let tail = field(&data, &mut pos);
            let canonical = field(&data, &mut pos);
            assert!(m.type_() == top && m.subtype() == sub);
            assert!(m.suffix().is_none() == tail.is_empty());
            if !tail.is_empty() { assert!(m.suffix().unwrap() == tail); }
            let out = m.essence();
            assert!(out.as_slice() == canonical);
            let again = mime::parse(&out).unwrap();
            assert!(again.essence() == out);
        }
        passed += 1;
    }
    assert!(passed != 0);
    println!("vector_test: {} passed, 0 failed", passed);
}
