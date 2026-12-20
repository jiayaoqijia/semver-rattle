# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Reading a version.** `Version::parse` gives a version that has this text and that the standard allows, or an error if
there is no such version whose numbers are below 2 ^ 64. So it takes no text that is wrong, and refuses none that is
right. [`semver/specs/Text.antt`](semver/specs/Text.antt) has the text of a version, and
[`Grammar.antt`](semver/specs/Grammar.antt) has what sections 9 and 10 allow in it.

**Writing it.** `Display` writes that text, if the format gives no width.

**Comparing.** `cmp_precedence` is the precedence of section 11, in
[`Precedence.antt`](semver/specs/Precedence.antt). `cmp` looks at the build metadata after that, in the order of the
Rust crate, since the standard has none. `==` compares part by part.

**Requirements.** `VersionReq::parse` gives what [`Requirements.antt`](semver/specs/Requirements.antt) reads from the
text, or an error if that reads nothing. `matches` follows [`Matching.antt`](semver/specs/Matching.antt), and `Display`
writes the text that `Text.antt` has.

These laws about the definitions are proved too:

| Theorem | Says |
|:--|:--|
| `one_version` in [`Reading.antt`](semver/specs/Lemmas/Reading.antt) | No text is the text of two versions |
| `read_back` in [`RoundTrip.antt`](semver/specs/Lemmas/RoundTrip.antt) | What `Version::parse` gives for the text of a version is that version |
| `version_total` in [`Orders.antt`](semver/specs/Lemmas/Orders.antt) | `cmp` is a total order. The same holds for `cmp_precedence`, pre-releases and build metadata |
| `version_tells` there | If `cmp` says that two versions are equal, they are the same in every part |
| `version_ties` there | `==` is true exactly if `cmp` says that two are equal |

The laws that Rust's documentation asks of `Eq`, `Ord` and `Hash` follow, and Rattle has them proved for the three
types.

**No call panics, and each one ends.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it the right error? | The contracts say when there is an error, and not which one. The tests compare the messages with the Rust crate's |
| What does a width do? | The tests compare padded versions. The contract of `Display` says nothing about a format with a width |
| Does the text of a requirement read back as the same one? | The tests check it for each requirement that they read. There is no theorem |
| Does it behave as the Rust crate does? | 419,888 cases give the same results. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

`Debug` has no contract either. The tests compare its text.

## What the proofs rest on

- **The definitions**, which are in `semver/specs`. The ones about versions quote the standard, with its section
  numbers. No standard defines requirements. Those definitions follow the source of the Rust crate, and where its
  documentation says something else, [they follow the
  code](README.md#where-the-rust-crates-pages-and-its-code-differ).
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library, such as
  that of `String`, and the text of a number.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
