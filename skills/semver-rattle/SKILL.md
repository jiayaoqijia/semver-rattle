---
name: semver-rattle
description: "Use semver-rattle, proved semantic versions for Rattle: parse, compare and write versions, and match them against requirements such as `^1.2` or `>=1.2.3, <1.8` as Cargo does. Use when Rattle code (.rt files) handles version numbers, such as to pick the newest version that is allowed, when porting Rust code that uses the `semver` crate, or when a proof has to say which of two versions is newer."
license: GPL-3.0-only
---

# semver-rattle

Versions by Semantic Versioning 2.0.0, and requirements by the rules of Cargo. The contracts are proved, so your own
proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `semver-rattle`. If there is none, clone `https://github.com/jiayaoqijia/semver-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "semver_rattle")
   local_path_override(module_name = "semver_rattle", path = "../semver-rattle")
   ```

3. Add `"@semver_rattle//semver"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use semver::{Version, VersionReq};

let version = Version::parse("1.2.3-beta.11+linux").unwrap();   // or "…".parse()
assert!((version.major, version.minor, version.patch) == (1, 2, 3));
assert!(version.pre.as_str() == "beta.11");
assert!(version.build.as_str() == "linux");
assert!(format!("{}", version) == "1.2.3-beta.11+linux");

let req = VersionReq::parse(">=1.2.3, <1.8").unwrap();
assert!(req.matches(&Version::new(1, 2, 3)));
assert!(Version::parse("1.2.3-beta.11").unwrap() < Version::new(1, 2, 3));
```

- **`<`, `==` and `cmp` look at build metadata.** `cmp_precedence` doesn't, as the standard says.
- **A requirement takes a pre-release only if it names one** of the same three numbers. `>=1.0.0` doesn't match
  2.0.0-beta, and `>=2.0.0-alpha` does.
- **No operator means `^`.** `1.2.3` is `^1.2.3`, as in Cargo. Write `=1.2.3` for this version only.
- **A prefix such as the `v` of `v1.2.3` is an error**, and so are spaces around a version. Take them off first.
- **`Prerelease` and `BuildMetadata` have `as_str`**, and don't turn into `&str` by themselves as in the Rust crate.
- **Not here**: the `serde` feature.

## Prove with it

`Rattle.semver.specs` has the definitions. In a contract, the fields `pre` and `build` of a version are lists of bytes,
and a requirement's `comparators` are a list.

| Word | Meaning |
|:--|:--|
| `text_of v` | The text of a version |
| `is_valid v` | Its pre-release and its build metadata are allowed, or empty |
| `precedence v w` | The order by section 11: `Less`, `Equal` or `Greater` |
| `version_cmp v w` | The order of `cmp` and `<`, which is `precedence` and then the build metadata |
| `matches v comparators` | Whether the version matches |

| After | The fact is |
|:--|:--|
| `let it = Version::parse(text)` | `known.parse-it.ensures.value`: if `it` is `Ok v`, then `text_of v ≡ text.now`, `is_valid v ≡ true` and each number is below `2 ^ 64`. If it is `Err _`, no `v` has these |
| `let yes = req.matches(&v)` | `known.matches-yes.ensures.value : result ≡ matches v req.now.comparators` |
| `let order = a.cmp(&b)` | `known.cmp-order.ensures.value : result ≡ version_cmp a b` |
| `let text = v.pre.as_str()` | `known.as_str-text.ensures.valid : allows true v.pre ≡ true`. Call it before a proof needs `is_valid v` |

`Rattle.semver.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `read_back v result valid major minor patch found` | What `Version::parse` gives for `text_of v` is `Ok v` |
| `one_version v w h k same` | Two valid versions with the same text are the same |
| `Orders.version_total` | `version_cmp` is a total order, with `antisymm` and `trans` |
| `Orders.version_tells v w e` | `version_cmp v w ≡ Equal` gives `v ≡ w` |

[`example/src/main.rt`](../../example/src/main.rt) picks the newest version that matches, and proves that no other match
is newer. It also writes a version as text and reads it again, where the proof needs `read_back`.

A `Comparator` that you make from its parts has an invariant to prove: a patch needs a minor, and a pre-release needs a
patch. With `pre: Prerelease::empty()`, `grind only known.empty.ensures.value` proves it. `Comparator::parse` needs no
proof.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
