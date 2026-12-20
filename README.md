<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">semver-rattle</h1>

<p align="center">
  <strong>Semantic versions and Cargo's requirements, proved correct</strong> <br /> The Rust crate <a
  href="https://github.com/dtolnay/semver"><code>semver</code></a>, rewritten in <a
  href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen"
  alt="proofs: machine-checked" /></a> <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe:
  none" /> <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" /> <a href="#tests"><img
  src="https://img.shields.io/badge/tested%20against%20semver%201.0.28-419%2C888%20cases-blue" alt="tested against
  semver 1.0.28: 419,888 cases" /></a> <a href="#security"><img
  src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img
  src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496"
  /></a> <a href="https://github.com/dtolnay/semver"><img
  src="https://img.shields.io/badge/port%20of-semver-dea584?logo=rust&amp;logoColor=white" alt="port of: semver" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform:
  x86-64 Linux" /> <a href="#use-it-with-an-ai-model"><img
  src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included"
  /></a> <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white"
  alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

A package manager reads versions, orders them, and picks one that a requirement allows. The rules have corners.
`1.0.0-rc.11` is newer than `1.0.0-rc.2`, but `1.0.0-rc11` is older than `1.0.0-rc2`. `^1.2` takes 1.10.0, and `^0.2`
doesn't take 0.10.0. Here the rules are written down next to the sections of [Semantic Versioning
2.0.0](https://semver.org/spec/v2.0.0.html), and a proof shows that the code follows them for every text and every
version.

```rust
use semver::{Version, VersionReq};

let req = VersionReq::parse("^1.2").unwrap();
assert!(req.matches(&Version::parse("1.10.0").unwrap()));
assert!(!req.matches(&Version::parse("2.0.0").unwrap()));

assert!(Version::parse("1.0.0-rc.11").unwrap() > Version::parse("1.0.0-rc.2").unwrap());
assert!(Version::parse("1.02.3").is_err());
```

| Claim | Basis |
|:--|:--|
| `Version::parse` takes the texts that the standard allows and no others, if the numbers fit 64 bits | **Proved**, for every text |
| Versions are ordered by section 11 of the standard, and by their build metadata only after that | **Proved**, for every two versions |
| A version that is written as text and read again is the same version | **Proved**, for every version |
| A requirement is read and matched by the rules in two files | **Proved**, for every requirement and version |
| It gives the same results as the Rust crate, error messages included, in 419,888 cases | **Tested** |
| From 28% less time than the Rust crate to 46% more, in twelve [benchmarks](#benchmarks) | **Measured**, on one machine |

**Related work.** Two other projects have a `semver` in or for Rattle.
[rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/semver) has
versions of three numbers, with requirements. Its contracts say when two versions are equal, and bound the lengths of
texts.
[rattlebones](https://github.com/bionicles/rattlebones/tree/4245c63cafccf38160f659b2d93906160064f488/semver) follows the
same Rust crate, with pre-releases, build metadata and requirements. Its page says that it is tested as Rust, and not
yet proved.

## Features

- **The whole grammar** of the standard, with pre-releases and build metadata.
- **Requirements as Cargo writes them**: `=`, `>`, `>=`, `<`, `<=`, `~`, `^`, `1.*`, and lists such as `>=1.2.3, <1.8`.
- **The order is a total order**, which agrees with `==` and with the hash. That is proved too, so sorted lists and maps
  of versions work.
- **The error messages of the Rust crate**, such as `invalid leading zero in minor version number`.
- **Every call ends**, and none panics.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/semver-rattle.git
cd semver-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/semver.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/semver.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "semver_rattle")
local_path_override(module_name = "semver_rattle", path = "../semver-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@semver_rattle//semver",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts speak of the
standard's rules, with its section numbers. This is most of section 11, from
[`semver/specs/Precedence.antt`](semver/specs/Precedence.antt):

```
-- 11.3: "a pre-release version has lower precedence than a normal version", whose pre-release is empty here.
-- 11.4: between two pre-releases, the first identifiers that differ decide, "from left to right". If there are none,
-- the longer list is greater, by 11.4.4.
pre_release_cmp x y =
    and_then (bool_cmp (is_empty x) (is_empty y))
      (list_cmp identifier_cmp (map identifier (identifiers x)) (map identifier (identifiers y)))

-- 11.2: "Major, minor, and patch versions are always compared numerically", in this order. 11.1 leaves the build out.
precedence v w =
    and_then (nat_cmp v.major w.major)
      (and_then (nat_cmp v.minor w.minor)
        (and_then (nat_cmp v.patch w.patch) (pre_release_cmp v.pre w.pre)))
```

The contract of `Version::parse` doesn't mention a parser at all. It says that the version is valid by sections 2, 9
and 10 and that the text is its text, or else that no version with numbers of 64 bits has this text.

```mermaid
flowchart LR
    src["<b>semver/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>semver/specs</b><br/>the standard's rules, and Cargo's"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>semver/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `Version::parse` | The version that has this text, or an error if there is none whose numbers fit 64 bits |
| `Prerelease::new`, `BuildMetadata::new` | The text itself, if section 9 or 10 allows it or if it is empty, and an error otherwise |
| `Display` for versions and their parts | The text by sections 2, 9 and 10, if no width is given |
| `Version::cmp_precedence` | The precedence of section 11 |
| `Ord` for `Version` | The precedence, and then the build metadata, in the order of the Rust crate |
| `VersionReq::parse`, `Comparator::parse` | What the text stands for by [`Requirements.antt`](semver/specs/Requirements.antt), or an error if it stands for nothing |
| `VersionReq::matches`, `Comparator::matches` | Whether the version matches by [`Matching.antt`](semver/specs/Matching.antt) |
| `Display` for requirements and comparators | The text by [`Text.antt`](semver/specs/Text.antt) |

Four laws follow from the definitions, and are proved as well:

- Reading the text of a version gives that version again (`read_back`), and no two versions have the same text
  (`one_version`).
- `cmp` is a total order for versions, pre-releases and build metadata.
- `==` is true exactly if `cmp` says that two are equal, and then they are the same in every part.
- Two versions that are equal have the same hash.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review. For versions, compare [`Grammar.antt`](semver/specs/Grammar.antt),
  [`Text.antt`](semver/specs/Text.antt) and [`Precedence.antt`](semver/specs/Precedence.antt) with the standard. No
  standard defines requirements, so the two files about them were written from the Rust crate's source.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs don't say which error a text gives, only that it gives one. They say nothing about padding, `Debug` or how
long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 989 | 515 | 3,192 |

That is about three lines of proof for each line of code. The largest parts are that the parser misses no valid text,
and that the order of identifiers, which the code finds digit by digit, is that of the numbers they stand for.

## Design

**Order.** A pre-release such as `rc.11` is stored as text. Two of them are compared identifier by identifier, without
turning digits into numbers, since the standard sets no limit on how many digits there are:

```mermaid
flowchart TD
    start["the next identifier of both"] --> kinds{"are they digits?"}
    kinds -- "only one is" --> mixed["<b>the digits are less</b>"]
    kinds -- "both are" --> length{"which has more digits?"}
    kinds -- "neither is" --> text["<b>byte by byte</b>"]
    length -- "one of them" --> longer["<b>that one is greater</b>"]
    length -- "they have the same" --> text
    text -- "no difference" --> more{"does one list end here?"}
    more -- "neither" --> start
    more -- "only one" --> ends["<b>the one that ends is less</b>"]
    more -- "both" --> same["<b>equal</b>"]
    classDef ask fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class kinds,length,more ask
    class mixed,longer,ends,same,text done
```

In build metadata, digits may start with zeros. The zeros are skipped first, and if nothing else differs, the identifier
with fewer digits is less. The standard doesn't order build metadata, and this is the Rust crate's order.

**Requirements.** A version matches if it satisfies every comparator. If it is a pre-release, then one of the
comparators must also name a pre-release of the same three numbers. So `>=1.0.0` doesn't take 2.0.0-beta, but `>=2.0.0-alpha` does.

**Memory.** A `Version` takes 72 bytes, and 40 in the Rust crate, which stores short identifiers without a heap.
Here a pre-release and build metadata are a `String` each, which needs no heap only if it is empty.

## API

| Part | Available |
|:--|:--|
| `Version` | `new`, `parse`, `cmp_precedence`, and its five public fields |
| `Prerelease`, `BuildMetadata` | `new`, `as_str`, `is_empty`, `EMPTY`, `empty`, `Default` |
| `VersionReq` | `parse`, `matches`, `STAR`, `star`, `Default`, `FromIterator`, and its public list of comparators |
| `Comparator`, `Op` | `parse`, `matches`, and public fields |
| For all of these except `Op` | `Display`, `Debug`, `Clone`, `PartialEq`, `Eq` and `Hash`, and `FromStr` for those with `parse` |
| For versions and their parts | `Ord` and `PartialOrd` |
| `Error` | `Display`, `Debug` and the trait `Error` |

### What is missing

- The `serde` feature.
- `Prerelease` and `BuildMetadata` don't dereference to `str`, because a target without a size isn't possible in Rattle.
  Call `as_str`.
- A `Comparator` that another crate makes from its parts needs a small proof there: a patch needs a minor, and a
  pre-release needs a patch. `Comparator::parse` needs none.
- A proof that the text of a requirement reads back as the same requirement. The tests check that for each one.

### Where the Rust crate's pages and its code differ

The documentation of `Op` gives an equivalent for some comparators. The code treats them differently for pre-releases,
and Cargo depends on the code. This library does what the code does, and the proofs are about that. With version 1.0.28:

| Requirement | By the documentation the same as | Version | The first matches | The second matches |
|:--|:--|:--|:--|:--|
| `^0.0.3-alpha` | `=0.0.3-alpha` | 0.0.3-beta | yes | no |
| `^1, >=1.2.3-alpha` | `=1, >=1.2.3-alpha` | 1.2.3-alpha | yes | no |
| `>1, >=2.0.0-alpha` | `>=2.0.0, >=2.0.0-alpha` | 2.0.0-alpha | yes | no |
| `~1.2.3, >=1.3.0-alpha` | `>=1.2.3, <1.3.0, >=1.3.0-alpha` | 1.3.0-alpha | no | yes |

For versions without a pre-release, no difference turned up among 80 small versions.

## Use it with an AI model

[`skills/semver-rattle`](skills/semver-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/semver-rattle
/plugin install semver-rattle@semver-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/semver-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Pick the newest version that a requirement allows, and prove that no other match is newer.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`semver/src`](semver/src) | The code, with its contracts |
| [`semver/specs`](semver/specs) | The rules of the standard and of requirements, and laws for callers |
| [`semver/proofs`](semver/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program answers 419,888 cases, and compares each answer with that of the Rust crate 1.0.28:

| Cases | What is compared |
|--:|:--|
| 79,531 | A version that is read: its text and `Debug` text, or the error with its message |
| 79,062 | The same for pre-releases and build metadata |
| 125,471 | The same for requirements and comparators, and whether the text of a requirement reads back |
| 49,400 | Two versions, by each order and by `==` |
| 86,304 | Whether a version matches a requirement, and each of its comparators |
| 120 | A version that is padded to a width |

The texts are all those of up to six characters from three small sets, and random ones, many of them with a few
characters changed. Numbers just below and above 2 ^ 64 are among them. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-one planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a number may start with a zero
- 2 ^ 64 is taken for a number of 64 bits
- a pre-release may start with a dot
- `01` is allowed in a pre-release
- build metadata can't have leading zeros
- an underscore is allowed instead of the hyphen
- `Prerelease::new` ignores the last character if it is wrong
- the patch is compared the wrong way round
- a pre-release is newer than its release
- numeric identifiers are compared as text
- letters come before digits
- the pre-release with fewer identifiers is newer
- `cmp` ignores build metadata
- `==` ignores build metadata
- the hash leaves out the build metadata
- build metadata is written after a hyphen
- `1.*` is written without its star
- there is no space after the comma
- `^0.2.3` takes 0.3.0
- `~1.2.3` takes 1.3.0
- `~1.2` takes a pre-release
- `<=` leaves out the version itself
- any comparator allows a pre-release
- a comparator allows pre-releases of other patches
- pre-releases match like any version
- `>=` is read as `>`
- no operator means `=`
- `1.*.3` is read
- 33 comparators are allowed
- `Comparator::parse` ignores what follows
- `*, 1` is read as `*`

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `semver` 1.0.28, compiled by rustc 1.97 with LTO, and in the last column also with
`-C target-feature=+avx2`, since Rattle always uses AVX2.

| Call | This crate | Rust, as it comes | Rust with AVX2 |
|:--|--:|--:|--:|
| parse `1.0.0` | 22.0 ns | **15.3 ns** | 16.5 ns |
| parse `12.345.6789` | 29.9 ns | 27.9 ns | **23.4 ns** |
| parse `1.2.3-beta.11` | 61.0 ns | **41.8 ns** | 49.4 ns |
| parse `1.2.3-alpha.1.beta+20261220.linux` | **106 ns** | 137 ns | 138 ns |
| parse requirement `^1.2.3` | **52.0 ns** | 57.9 ns | 60.5 ns |
| parse requirement `>=1.2.3, <1.8.0` | **81.1 ns** | 90.6 ns | 95.8 ns |
| compare `1.2.3` and `1.2.4` | 4.4 ns | **3.7 ns** | 4.0 ns |
| compare `1.2.3-beta.2` and `1.2.3-beta.11` | **42.9 ns** | 59.5 ns | 67.6 ns |
| match `1.7.2` with `^1.2.3` | 7.6 ns | **7.1 ns** | 8.2 ns |
| match `1.7.2` with `>=1.2.3, <1.8.0` | 13.0 ns | **11.6 ns** | **11.6 ns** |
| write `12.345.6789` | 149 ns | **129 ns** | 132 ns |
| write `1.2.3-alpha.1.beta+20261220.linux` | **184 ns** | 217 ns | 220 ns |

These are the best of 20 runs, with the three programs in turn, on a shared cloud machine (Intel Xeon at 2.2 GHz), so
small differences mean little. Compared with Rust as it comes, this crate is faster at reading requirements, at
comparing pre-releases, and at reading and writing the long version. It is slower in the other seven rows, and most so
at reading short versions. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Which comparison do I want?

`cmp_precedence` is the standard's, and calls versions equal that differ only in build metadata. `<`, `==` and `cmp`
also look at that, so that versions can be sorted and used as keys. The Rust crate does the same.

### Why does my requirement not match a pre-release?

Because no comparator names one of the same three numbers. `^1.2.3` doesn't take 1.3.0-beta, and `>=1.3.0-alpha` does.

### Why is an error returned for a version that the standard allows?

A number has to be below 2 ^ 64. The standard sets no limit. Identifiers can have any number of digits.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `semver` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //semver:semver.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/semver-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

semver-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`semver`](https://github.com/dtolnay/semver) by David Tolnay, which is under the MIT license or
the Apache License 2.0. Its author has no part in this port. The rules for versions are those of [Semantic Versioning
2.0.0](https://semver.org/spec/v2.0.0.html) by Tom Preston-Werner. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from
where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
