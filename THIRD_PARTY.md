# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `semver`

By David Tolnay, under the [MIT](licenses/semver/LICENSE-MIT) license or the [Apache License
2.0](licenses/semver/LICENSE-APACHE), as you choose.

| Files | Follow |
|:--|:--|
| `semver/src/lib.rt`, `semver/src/req.rt` | The interface of version 1.0.28, in its `src/lib.rs`: the names, the signatures and what each function does. The matching follows its `src/eval.rs` |
| `semver/src/parse.rt`, `semver/src/requirement.rt` | Its `src/parse.rs`: the syntax of requirements, and which error a text gives |
| `semver/src/error.rt`, `semver/src/show.rt` | Its `src/error.rs` and `src/display.rs`: the messages, and the text of requirements |
| `semver/src/order.rt` | The order of build metadata in its `src/impls.rs` |
| `semver/specs/Matching.antt`, `semver/specs/Requirements.antt` | The same rules, written as definitions |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Semantic Versioning 2.0.0

[The standard](https://semver.org/spec/v2.0.0.html) is by Tom Preston-Werner, under the [Creative Commons Attribution
3.0](https://creativecommons.org/licenses/by/3.0/) license. Comments in `semver/specs` quote short passages of its
sections 9, 10 and 11.

## Other rewrites for Rattle

[rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/semver) and
[rattlebones](https://github.com/bionicles/rattlebones/tree/4245c63cafccf38160f659b2d93906160064f488/semver) have a
`semver` too. Nothing here comes from there.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
