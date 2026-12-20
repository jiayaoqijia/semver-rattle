// Copyright 2026 The semver-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What a crate `semver` answers in each kind of case. This file compiles against this crate and against the Rust crate.

use semver::{BuildMetadata, Comparator, Prerelease, Version, VersionReq};
use std::cmp::Ordering;
use std::fmt::{Debug, Display};

fn outcome<T: Display + Debug>(result: Result<T, semver::Error>) -> String {
    match result {
        Ok(it) => format!("{} {:?}", it, it),
        Err(error) => format!("! {} {:?}", error, error),
    }
}

// Also whether it is `*`, whether the comparators make the same requirement again, and whether the text does.
fn requirement(text: &str) -> String {
    let mut out = outcome(VersionReq::parse(text));
    if let Ok(req) = VersionReq::parse(text) {
        let collected: VersionReq = req.comparators.iter().cloned().collect();
        let again = VersionReq::parse(format!("{}", req).as_str()).unwrap();
        out.push(' ');
        out.push(digit(req == VersionReq::STAR));
        out.push(digit(collected == req));
        out.push(digit(again == req));
    }
    out
}

fn sign(order: Ordering) -> char {
    match order {
        Ordering::Less => '<',
        Ordering::Equal => '=',
        Ordering::Greater => '>',
    }
}

fn digit(yes: bool) -> char {
    if yes { '1' } else { '0' }
}

fn compared(one: &Version, other: &Version) -> String {
    let mut out = String::new();
    out.push(sign(one.cmp(other)));
    out.push(sign(one.cmp_precedence(other)));
    out.push(sign(one.pre.cmp(&other.pre)));
    out.push(sign(one.build.cmp(&other.build)));
    out.push(digit(one == other));
    out.push(digit(one < other));
    out.push(digit(one.pre == Prerelease::EMPTY));
    out.push(digit(one.build == BuildMetadata::EMPTY));
    out
}

// For the whole requirement, and then for each comparator alone.
fn matched(req: &VersionReq, version: &Version) -> String {
    let mut out = String::new();
    out.push(digit(req.matches(version)));
    for comparator in req.comparators.iter() {
        out.push(digit(comparator.matches(version)));
    }
    out
}

fn padded(version: &Version, width: usize) -> String {
    format!(
        "[{:w$}] [{:<w$}] [{:>w$}] [{:^w$}] [{:*^w$}] [{:é>w$}]",
        version, version, version, version, version, version, w = width
    )
}

fn number(text: &str) -> usize {
    let mut value = 0;
    for byte in text.as_bytes() {
        value = value * 10 + (*byte - b'0') as usize;
    }
    value
}

/// The kinds are:
///
/// - `v`, `p`, `b`, `r`, `o`: the text and the `Debug` text of a version, a pre-release, build metadata, a requirement
///   or a comparator, or else the error
/// - `c`: the orders of two versions, and what the first one leaves out
/// - `m`: whether a version matches a requirement
/// - `w`: the text of a version, padded to a width
pub fn answer(kind: u8, one: &str, other: &str) -> String {
    match kind {
        b'v' => outcome(Version::parse(one)),
        b'p' => outcome(Prerelease::new(one)),
        b'b' => outcome(BuildMetadata::new(one)),
        b'r' => requirement(one),
        b'o' => outcome(Comparator::parse(one)),
        b'c' => compared(&Version::parse(one).unwrap(), &Version::parse(other).unwrap()),
        b'm' => matched(&VersionReq::parse(one).unwrap(), &Version::parse(other).unwrap()),
        _ => padded(&Version::parse(one).unwrap(), number(other)),
    }
}
