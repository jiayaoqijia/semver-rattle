// Copyright 2026 The semver-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times versions and requirements. This file also compiles against the Rust crate `semver`, with which it compares: see
// README.md.

use semver::{Version, VersionReq};
use std::cmp::Ordering;
use std::hint::black_box;
use std::time::Instant;

const ROUNDS: u64 = 200000;

// The best of 7 runs.
fn time(name: &str, rounds: u64, work: impl Fn() -> usize) {
    let mut best = u64::MAX;
    for _ in 0..7 {
        let mut sum = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            sum += work();
        }
        let nanos = start.elapsed().as_nanos() as u64;
        black_box(sum);
        if nanos < best {
            best = nanos;
        }
    }
    let tenths = best * 10 / rounds;
    println!("{:<48} {:>7}.{} ns", name, tenths / 10, tenths % 10);
}

fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn parse(name: &str, text: &str) {
    time(name, ROUNDS, || Version::parse(black_box(text)).unwrap().major as usize);
}

fn parse_req(name: &str, text: &str) {
    time(name, ROUNDS, || VersionReq::parse(black_box(text)).unwrap().comparators.len());
}

fn compare(name: &str, one: &str, other: &str) {
    let (one, other) = (version(one), version(other));
    time(name, ROUNDS, || (black_box(&one).cmp(black_box(&other)) == Ordering::Less) as usize);
}

fn matches(name: &str, req: &str, text: &str) {
    let (req, version) = (VersionReq::parse(req).unwrap(), version(text));
    time(name, ROUNDS, || black_box(&req).matches(black_box(&version)) as usize);
}

fn write(name: &str, text: &str) {
    let version = version(text);
    time(name, ROUNDS, || format!("{}", black_box(&version)).len());
}

pub fn all() {
    parse("parse 1.0.0", "1.0.0");
    parse("parse 12.345.6789", "12.345.6789");
    parse("parse 1.2.3-beta.11", "1.2.3-beta.11");
    parse("parse 1.2.3-alpha.1.beta+20261220.linux", "1.2.3-alpha.1.beta+20261220.linux");
    parse_req("parse requirement ^1.2.3", "^1.2.3");
    parse_req("parse requirement >=1.2.3, <1.8.0", ">=1.2.3, <1.8.0");
    compare("compare 1.2.3 and 1.2.4", "1.2.3", "1.2.4");
    compare("compare 1.2.3-beta.2 and 1.2.3-beta.11", "1.2.3-beta.2", "1.2.3-beta.11");
    matches("match 1.7.2 with ^1.2.3", "^1.2.3", "1.7.2");
    matches("match 1.7.2 with >=1.2.3, <1.8.0", ">=1.2.3, <1.8.0", "1.7.2");
    write("write 12.345.6789", "12.345.6789");
    write("write 1.2.3-alpha.1.beta+20261220.linux", "1.2.3-alpha.1.beta+20261220.linux");
}
