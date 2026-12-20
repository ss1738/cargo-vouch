# cargo-vouch

Prove that a loop-light Rust function cannot panic, without writing a harness or a spec.

`cargo-vouch` reads a Rust source file, generates a [Kani](https://github.com/model-checking/kani)
proof harness for every free function in it, runs bounded model checking, and reports one
verdict per function with a concrete counterexample when a panic is reachable.

```console
$ cargo-vouch find_max.rs
🔴 BUG  `find_max`  panic reachable on ordinary input:
     • called `Option::unwrap()` on a `None` value
     reachable with input(s), in order: 0 (usize → empty vector)
```

`cargo test` checks the inputs you wrote down. A bounded proof checks every input within the
bounds, so it finds the empty slice, the zero divisor, and the `i32::MAX` overflow you did not
think to test.

## Scope

cargo-vouch is built for functions whose risk lives in arithmetic, indexing, or an `unwrap`:

```rust
fn page_count(total: i32, per_page: i32) -> i32 { (total + per_page - 1) / per_page } // 🔴 divide by zero
fn mean(xs: &[i32]) -> i32 { xs.iter().sum::<i32>() / xs.len() as i32 }               // 🔴 empty slice
fn charge(o: Order) -> u64 { o.qty * o.price }                                        // 🟡 overflow
fn parse_port(s: &str) -> u16 { s.parse().unwrap() }                                  // 🔴 unwrap on Err
fn clamp_page(p: i32, max: i32) -> i32 { if p > max { max } else if p < 0 { 0 } else { p } } // ✅ panic-free
```

It is not a general verifier. Functions dominated by data-dependent or nested loops (parsers,
string algorithms) exceed what bounded model checking can unwind, and cargo-vouch reports them
as INCONCLUSIVE. On two unmodified crates from crates.io (`roman`, `levenshtein`), all six
functions came back INCONCLUSIVE; see [REAL_WORLD_VALIDATION.md](REAL_WORLD_VALIDATION.md).
INCONCLUSIVE is never a pass.

## Install

cargo-vouch drives Kani, so install Kani first:

```bash
cargo install --locked kani-verifier
cargo kani setup
cargo install cargo-vouch
```

To build from source:

```bash
git clone https://github.com/ss1738/cargo-vouch
cargo install --path cargo-vouch/cli
```

Run `cargo-vouch --selftest` once after installing. It verifies one known-buggy and one
known-safe function and fails loudly if Kani is not wired up correctly, so a broken setup can
never report everything as VERIFIED.

## Verdicts

| Verdict | Meaning | Exit code |
|---|---|---|
| 🔴 BUG | A panic is reachable on ordinary input. The triggering input is printed. | 1 |
| 🟡 UNGUARDED | Safe on ordinary input, but overflows at the extremes (`i32::MAX`, `i32::MIN`). | 0 |
| ✅ VERIFIED | Panic-free for every input within the bounds. | 0 |
| ⏱️ INCONCLUSIVE | No verdict within the time limit or bounds. Not a pass, not a bug. | 2 |
| ⏭ unsupported | The signature uses a type outside the supported scope. Skipped. | 0 |

The exit code for a file is 1 if any function fails the `--fail-on` gate. A file containing a
single INCONCLUSIVE function exits 2.

BUG and UNGUARDED come from running every harness twice: once over the full integer range
(strict) and once with values limited to ±1000 (realistic). A panic that survives the realistic
run is a BUG. One that only appears at the extremes is UNGUARDED. This is what keeps `a + b`
from being reported as a bug, while still telling you it can overflow.

## Usage

```console
$ cargo-vouch path/to/file.rs          # every function in one file, detailed report
$ cargo-vouch src/                     # every .rs file under a directory, summary table
$ cargo-vouch --json src/ | jq .summary
$ cargo-vouch --emit file.rs           # print the generated harness without running it
```

### Batch mode

Several files or a directory produce one row per function:

```console
$ cargo-vouch examples/dogfood/pagination.rs examples/dogfood/geometry.rs
cargo-vouch batch: 2 file(s), 2 workers, ≤600s/mode each

  page_count             🔴 BUG  ← -1, 0
  offset                 🟡 UNGUARDED
  clamp_page             ✅ VERIFIED
  items_on_page          🟡 UNGUARDED
  manhattan              🟡 UNGUARDED
  rect_area              🟡 UNGUARDED
  midpoint_x             🟡 UNGUARDED
  scale                  🟡 UNGUARDED

────
1 BUG · 6 UNGUARDED · 1 VERIFIED · 0 other
```

`--fail-on` sets what fails the run: `bug` (default), `unguarded` (BUG or UNGUARDED), or
`inconclusive` (anything that is not VERIFIED).

Files are verified in parallel, but concurrency is deliberately low (about a quarter of the
cores, at most 3). Kani and CBMC are already multi-threaded, and oversubscribing the machine
pushes individual proofs past their time limit.

### JSON

`--json` prints `{"results": [...], "summary": {...}}`, with one entry per function containing
`name`, `verdict`, `checks`, and `witness`. Exit codes are the same as in text mode.

### Postconditions

`--prove` checks a boolean Rust expression over `result` and the parameter names, within the
realistic bounds:

```console
$ cargo-vouch --prove 'result >= 0' examples/prove/abs_val.rs
✅ PROVEN  `abs_val`  result >= 0 holds for all inputs in bounds.

$ cargo-vouch --prove 'result.len() == xs.len()' examples/prove/double_all.rs
✅ PROVEN  `double_all`  result.len() == xs.len() holds for all inputs in bounds.

$ cargo-vouch --prove 'result > 0' examples/prove/abs_val.rs
🔴 VIOLATED  `abs_val`  result > 0 can be false (or the fn panics first):
     • vouch postcondition
     counterexample input(s), in order: 0
```

PROVEN exits 0, VIOLATED exits 1, and INCONCLUSIVE exits 2.

## Bounds and timing

| Option | Default | Controls |
|---|---|---|
| `--bound N` | 3 | Maximum length of a `Vec` or slice |
| `--unwind N` | 5 | Loop unrolling depth |
| `--str-bound N` | 1 | Maximum length of a `&str` or `String` |
| `--str-unwind N` | 2 | Loop unrolling depth for string harnesses |

A VERIFIED result is a proof within these bounds and nothing more. Raising them gives stronger
guarantees and slower runs.

Strings are roughly ten times more expensive than integers or vectors because of UTF-8
decoding, which is why they have separate, lower defaults. A string length of 1 still covers
the empty string, where most string panics (`.chars().next().unwrap()`, `.parse().unwrap()`)
occur.

All harnesses in a file share one Kani run per mode, with a budget of 600 seconds per function,
capped at 2400 seconds per mode. Straight-line arithmetic and struct fields verify in about a
second, strings in about 30 seconds. Iterator reductions such as `.iter().max().unwrap()` are much slower and
can take several minutes per function. Put slow functions in their own file so they cannot use
up the time budget of fast ones.

## Supported signatures

Free functions in safe Rust (methods are skipped) with parameters of these types:

- integers (`i8` to `i64`, `u8` to `u64`, `isize`, `usize`), `bool`, `f32`, `f64`
- `Vec<T>` and `Option<T>` of any supported type
- `&[int]`, `&mut [int]`, `&Vec<int>` (mutation through `&mut` is checked too)
- `&str` and `String`
- tuples of integers
- structs and enums defined in the same file, built from supported types

Floats have no strict/realistic split because float arithmetic does not panic. Kani's NaN and
float undefined-behaviour checks run instead, so a reachable `0.0 / 0.0` is reported as a BUG.

Out of scope: functional correctness ("does it sort?"), `unsafe`, generics and traits,
recursion, unbounded loops, external crates, and types defined outside the file. These are
skipped as unsupported rather than answered incorrectly.

## CI

The [verify workflow](.github/workflows/verify.yml) in this repository is a working example.
Installing Kani takes a few minutes, so run it on a schedule or on demand rather than on every
push:

```yaml
- name: Install Kani
  run: cargo install --locked kani-verifier && cargo kani setup
- name: Install cargo-vouch
  run: cargo install cargo-vouch
- name: Check Kani wiring
  run: cargo-vouch --selftest
- name: Prove verify/ is panic-free
  run: cargo-vouch verify/
```

## How it works

1. Parse every free function with `syn`.
2. Generate a Kani harness in which each parameter is a bounded symbolic value
   (`i32` becomes `kani::any()`, `Vec<i32>` a symbolic vector of length at most `--bound`).
3. Run the harnesses in strict and realistic mode.
4. Classify each function from both runs. A function only counts as VERIFIED if both runs
   finished and reported success. Missing, incomplete, or contradictory output is
   INCONCLUSIVE.
5. Translate Kani's counterexample into readable values, such as `0 (usize → empty vector)`.

## Evidence

- [RESULTS.md](RESULTS.md): verdicts on 14 small utility functions, the bugs found, and the
  fixed versions proven panic-free.
- [REAL_WORLD_VALIDATION.md](REAL_WORLD_VALIDATION.md): results on two unmodified crates,
  and why loop-heavy code is out of reach.
- [`examples/`](examples/): every input file used in the documentation and tests.

## License

MIT
