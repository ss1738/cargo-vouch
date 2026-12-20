# Real-world validation

[RESULTS.md](RESULTS.md) covers small functions written for this repository. This page covers
code that was not: two crates taken from crates.io and run at default settings. Every verdict
is listed.

## Setup

The function bodies are copied verbatim into
[`examples/realworld/`](examples/realworld/). Only the crate-level
`#![doc = include_str!(...)]` attributes and test modules were removed, because they do not
compile outside their crate.

```bash
cargo-vouch examples/realworld/roman_api.rs   # roman 0.2.1, five public functions
cargo-vouch examples/realworld/lev.rs         # levenshtein 1.0.5
```

## Result: 6 of 6 INCONCLUSIVE

| Crate | Function | Parameters | Verdict |
|---|---|---|---|
| `roman` 0.2.1 | `to(n: i32)` | integer | ⏱️ INCONCLUSIVE |
| `roman` 0.2.1 | `to_lower(n: i32)` | integer | ⏱️ INCONCLUSIVE |
| `roman` 0.2.1 | `from(txt: &str)` | string | ⏱️ INCONCLUSIVE |
| `roman` 0.2.1 | `from_lower(txt: &str)` | string | ⏱️ INCONCLUSIVE |
| `roman` 0.2.1 | `from_lax(txt: &str)` | string | ⏱️ INCONCLUSIVE |
| `levenshtein` 1.0.5 | `levenshtein(a: &str, b: &str)` | two strings | ⏱️ INCONCLUSIVE |

No function received a BUG, UNGUARDED, or VERIFIED verdict. With cargo-vouch 0.4.2 and
Kani 0.67, raising the bounds to `--unwind 20 --str-bound 8 --str-unwind 8` gave the same six
INCONCLUSIVE results after 100 minutes.

## Why

Each of these functions loops a number of times that depends on its input, and bounded model
checking only unrolls loops to a fixed depth:

- `roman::to` runs `while n >= value { n -= value; out.push_str(name) }`, up to about 3999
  iterations for a valid input.
- `roman::from_lax` iterates `txt.chars().rev()`, calls `to_ascii_uppercase()`, and searches a
  seven-entry table with `.iter().find()`. Even with `--str-unwind 8` it timed out.
- `roman::from` and `roman::from_lower` call `to` and inherit its loop.
- `levenshtein` builds a cache with `(1..).take(n).collect()` and runs a nested loop over the
  characters of both strings.

Raising `--unwind` or `--str-unwind` does not help. It replaces an unstable result with a
timeout, and both are reported as INCONCLUSIVE.

## What this means

cargo-vouch finds bugs that live in arithmetic, indexing, or an `unwrap`: division by zero,
`unwrap` on an empty collection, `i32::MIN` overflow, `parse().unwrap()` on empty input. It is
not a tool you can point at arbitrary Rust and expect a verdict. On parsers, string algorithms,
and other code dominated by data-dependent loops, expect INCONCLUSIVE.

The tool does not report a pass it could not prove. This is a limit of bounded model checking,
not a classification error.
