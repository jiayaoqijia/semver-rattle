// Copyright 2026 The semver-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Compares the answers of this crate with those in the file named on the command line, which tests/oracle wrote.
// A line has the kind of the case, two texts, and the answer of the Rust crate, with a tab between them.

mod answers;

// Where the byte is, from `from` on, or the end.
fn find(data: &[u8], from: usize, byte: u8) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != byte {
        i += 1;
    }
    i
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let one = from + 2;
        let one_end = find(&data, one, b'\t');
        let other_end = find(&data, one_end + 1, b'\t');
        let end = find(&data, other_end + 1, b'\n');
        let first = String::from_utf8(data[one..one_end].to_vec()).unwrap();
        let second = String::from_utf8(data[one_end + 1..other_end].to_vec()).unwrap();
        let answer = answers::answer(data[from], &first, &second);
        if answer.as_bytes() == &data[other_end + 1..end] {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("wrong: {} {:?} {:?} gives {}", data[from] as char, first, second, answer);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
