// Copyright 2026 The semver-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `semver` 1.0.28.
//! `tests/vector_test/src/answers.rs` says which kinds of cases there are.

#[path = "../../vector_test/src/answers.rs"]
mod answers;

use std::io::Write;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % limit as u64) as usize
    }

    fn one<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }
}

const NUMBERS: [&str; 10] = ["0", "0", "1", "1", "2", "3", "9", "10", "100", "18446744073709551615"];

const ODD_NUMBERS: [&str; 8] = [
    "01", "00", "", "1844674407370955161", "18446744073709551616", "18446744073709551620", "18446744073709551609",
    "184467440737095516150",
];

const IDENTIFIERS: [&str; 20] = [
    "alpha", "beta", "rc", "rc1", "0", "1", "2", "9", "10", "11", "a", "A", "b", "-", "--", "-1", "0a", "x",
    "18446744073709551616", "340282366920938463463374607431768211456",
];

const ODD_IDENTIFIERS: [&str; 5] = ["01", "00", "000", "010", ""];

const OPERATORS: [&str; 8] = ["", "=", ">", ">=", "<", "<=", "~", "^"];

const WILDCARDS: [&str; 3] = ["*", "x", "X"];

const CHARACTERS: [&str; 34] = [
    "0", "1", "2", "9", ".", ".", "-", "+", "a", "z", "A", "Z", "x", "X", "*", "*", "<", ">", "=", "~", "^", ",", ",",
    " ", " ", "/", ":", "@", "[", "`", "{", "\0", "é", "😀",
];

// Mostly a usual one, so that many texts can be read.
fn usual<'a>(random: &mut Random, usual: &[&'a str], odd: &[&'a str]) -> &'a str {
    if random.below(16) == 0 { random.one(odd) } else { random.one(usual) }
}

fn number(random: &mut Random) -> &'static str {
    usual(random, &NUMBERS, &ODD_NUMBERS)
}

fn identifiers(random: &mut Random, most: usize) -> String {
    let count = 1 + random.below(most);
    (0..count).map(|_| usual(random, &IDENTIFIERS, &ODD_IDENTIFIERS)).collect::<Vec<_>>().join(".")
}

fn version(random: &mut Random) -> String {
    let mut text = format!("{}.{}.{}", number(random), number(random), number(random));
    if random.below(2) == 0 {
        text += "-";
        text += &identifiers(random, 4);
    }
    if random.below(3) == 0 {
        text += "+";
        text += &identifiers(random, 3);
    }
    text
}

fn comparator(random: &mut Random) -> String {
    let mut text = String::from(usual(random, &OPERATORS, &["==", "!", "=>"]));
    text += random.one(&["", "", "", " ", "  "]);
    text += &match random.below(12) {
        0 => String::from(random.one(&WILDCARDS)),
        1 => String::from(number(random)),
        2 => format!("{}.{}", number(random), number(random)),
        3 => format!("{}.{}", number(random), random.one(&WILDCARDS)),
        4 => format!("{}.{}.{}", number(random), number(random), random.one(&WILDCARDS)),
        5 => format!("{}.{}.{}", number(random), random.one(&WILDCARDS), random.one(&["*", "x", "1"])),
        _ => version(random),
    };
    text
}

// Some texts as they are, and some with a few characters changed.
fn changed(random: &mut Random, text: String) -> String {
    let mut text: Vec<String> = text.chars().map(String::from).collect();
    for _ in 0..[0, 0, 0, 0, 1, 1, 2, 3][random.below(8)] {
        let at = random.below(text.len() + 1);
        match random.below(3) {
            0 => text.insert(at, String::from(random.one(&CHARACTERS))),
            1 if at < text.len() => text[at] = String::from(random.one(&CHARACTERS)),
            _ if at < text.len() => drop(text.remove(at)),
            _ => {}
        }
    }
    text.concat()
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random(20261220);
    let mut case = |kind: u8, one: &str, other: &str| {
        let answer = answers::answer(kind, one, other);
        writeln!(out, "{}\t{one}\t{other}\t{answer}", kind as char).unwrap();
    };

    // All short texts of a few characters
    for characters in ["01.-+", "1.x*", "01a-."] {
        let characters: Vec<char> = characters.chars().collect();
        for len in 0..=6_u32 {
            for mut index in 0..characters.len().pow(len) {
                let mut text = String::new();
                for _ in 0..len {
                    text.push(characters[index % characters.len()]);
                    index /= characters.len();
                }
                match characters[1] {
                    '.' => case(b'r', &text, ""),
                    _ if characters[2] == 'a' => {
                        case(b'p', &text, "");
                        case(b'b', &text, "");
                    }
                    _ => case(b'v', &text, ""),
                }
            }
        }
    }

    // Random texts
    let mut versions = Vec::new();
    for _ in 0..60000 {
        let text = version(&mut random);
        let text = changed(&mut random, text);
        case(b'v', &text, "");
        if semver::Version::parse(&text).is_ok() {
            versions.push(text);
        }
    }
    for _ in 0..20000 {
        let text = identifiers(&mut random, 4);
        let text = changed(&mut random, text);
        case(b'p', &text, "");
        case(b'b', &text, "");
    }
    for _ in 0..60000 {
        let count = [1, 1, 2, 3][random.below(4)];
        let pieces: Vec<String> = (0..count).map(|_| comparator(&mut random)).collect();
        let text = pieces.join(random.one(&[",", ", ", " , ", ",  "]));
        let text = changed(&mut random, text);
        case(b'r', &text, "");
        case(b'o', &text, "");
    }
    for count in 30..=34 {
        case(b'r', &vec!["1"; count].join(","), "");
        case(b'r', &(vec!["1"; count].join(",") + ","), "");
    }

    // Orders: all pairs of some versions that are close, and random pairs
    let mut close = Vec::new();
    for numbers in ["1.2.3", "1.2.4", "1.10.0"] {
        for tail in [
            "", "-0", "-1", "-2", "-10", "-a", "-a.0", "-a.1", "-a.1.0", "-a.b", "-a-", "-A", "--", "-0a", "-00a",
            "-alpha", "-alpha.beta", "-beta.2", "-beta.11", "-rc.1", "-99999999999999999999",
            "-100000000000000000000", "+0", "+00", "+1", "+01", "+001", "+2", "+02", "+10", "+a", "+a.0", "+a.00",
            "+0a", "+99999999999999999999", "+100000000000000000000", "+0100000000000000000000", "-1+1", "-1+01",
            "-a+b",
        ] {
            close.push(format!("{numbers}{tail}"));
        }
    }
    for one in &close {
        for other in &close {
            case(b'c', one, other);
        }
    }
    for _ in 0..30000 {
        let (one, other) = (random.below(versions.len()), random.below(versions.len()));
        case(b'c', &versions[one], &versions[other]);
    }
    for one in versions.iter().take(5000) {
        case(b'c', one, one);
    }

    // Matching
    let partial = [
        "0", "1", "0.0", "0.2", "1.0", "1.2", "0.0.0", "0.0.3", "0.2.3", "1.0.0", "1.2.3", "0.0.3-beta.2",
        "0.2.3-beta.2", "1.2.3-beta.2", "1.2.3-beta.2+x", "1.0.0-0",
    ];
    let mut near = Vec::new();
    for major in 0..=2 {
        for minor in 0..=3 {
            for patch in [0, 2, 3, 4] {
                for pre in ["", "-alpha", "-beta.2", "-beta.3"] {
                    near.push(format!("{major}.{minor}.{patch}{pre}"));
                }
            }
        }
    }
    for text in partial {
        for op in OPERATORS {
            for version in &near {
                case(b'm', &format!("{op}{text}"), version);
            }
        }
    }
    for text in ["*", "0.*", "1.*", "0.0.*", "0.2.*", "1.2.*", "1.*.*", ">1.*", "<=1.2.*"] {
        for version in &near {
            case(b'm', text, version);
        }
    }
    for _ in 0..60000 {
        let count = 2 + random.below(2);
        let pieces: Vec<String> =
            (0..count).map(|_| format!("{}{}", random.one(&OPERATORS), random.one(&partial))).collect();
        let text = pieces.join(", ");
        let mut at = random.below(near.len());
        if random.below(2) == 0 {
            // The next version that matches, if there is one
            let req = semver::VersionReq::parse(&text).unwrap();
            let fits = |at: &usize| req.matches(&semver::Version::parse(&near[*at % near.len()]).unwrap());
            at = (at..at + near.len()).find(fits).unwrap_or(at) % near.len();
        }
        case(b'm', &text, &near[at]);
    }

    // Padding
    for text in ["1.2.3", "0.10.200-alpha.1+x.y", "1.0.0+b"] {
        for width in 0..40 {
            case(b'w', text, &width.to_string());
        }
    }
}
