# Results on small utility code

These are the kind of small helper modules that real projects ship, kept in
[`examples/dogfood/`](examples/dogfood/). Every verdict below was produced by cargo-vouch 0.4.2
with Kani 0.67 at default bounds on an Apple M-series Mac. Nothing is omitted. Reproduce any
row with `cargo-vouch examples/dogfood/<file>.rs`.

## pagination.rs

| Function | Verdict | Reason |
|---|---|---|
| `page_count(total, per_page)` | 🔴 BUG | divide by zero when `per_page == 0`; witness `total = -1, per_page = 0` |
| `offset(page, per_page)` | 🟡 UNGUARDED | `page * per_page` overflows |
| `clamp_page(page, max)` | ✅ VERIFIED | panic-free |
| `items_on_page(...)` | 🟡 UNGUARDED | multiplication and subtraction can overflow |

`page_count` is a bug that ships easily: a `per_page` of 0 from a query parameter or a config
file panics the process, and tests written with sensible page sizes never reach it.
`clamp_page` was written defensively and is proven panic-free. The whole file takes about
3 seconds.

## geometry.rs

| Function | Verdict | Reason |
|---|---|---|
| `manhattan(a, b)` | 🟡 UNGUARDED | subtraction overflows, and `.abs()` overflows at `i32::MIN` |
| `rect_area(w, h)` | 🟡 UNGUARDED | `w * h` overflows |
| `midpoint_x(a, b)` | 🟡 UNGUARDED | `a.0 + b.0` overflows before the division |
| `scale(v, factor)` | 🟡 UNGUARDED | `v.0 * factor` overflows |

These are correct for ordinary inputs and overflow only at the extremes, so they are reported
as UNGUARDED rather than BUG.

## stats.rs

| Function | Verdict | Reason |
|---|---|---|
| `total(xs)` | 🟡 UNGUARDED | `.sum()` overflows |
| `mean(xs)` | 🔴 BUG | divide by zero on an empty slice; witness: empty vector |
| `abs_total(xs)` | 🟡 UNGUARDED | `.sum()` overflows, and `x.abs()` overflows at `i32::MIN` |

The file takes about 30 seconds.

## stats_max.rs, stats_min.rs, stats_spread.rs

| File | Function | Verdict | Reason |
|---|---|---|---|
| `stats_max.rs` | `maximum(xs)` | 🔴 BUG | `.max().unwrap()` on an empty slice; witness: empty vector |
| `stats_min.rs` | `minimum(xs)` | 🔴 BUG | `.min().unwrap()` on an empty slice; witness: empty vector |
| `stats_spread.rs` | `spread(xs)` | ⏱️ INCONCLUSIVE | did not finish (see below) |

`.iter().max().unwrap()` and `.iter().min().unwrap()` are slow under Kani: `maximum` and
`minimum` take about 2 minutes each, alone in a file.

`spread` calls both, so its file has to contain all three functions, and all harnesses in a
file share one Kani run. That run did not finish within 50 minutes. cargo-vouch's budget for a
three-function file is 30 minutes per mode, after which it reports INCONCLUSIVE.

The same effect hides fast results. With all six statistics functions in one file, every one
came back INCONCLUSIVE, including `mean`, which takes seconds on its own. Moving the slow
functions into separate files restored the verdicts above. If a whole file comes back
INCONCLUSIVE, look for one slow function and move it out.

## Fix, then prove the fix

The pagination bugs were fixed with the guards the report asked for
([`pagination_fixed.rs`](examples/dogfood/pagination_fixed.rs)):

```rust
fn page_count(total: i32, per_page: i32) -> i32 {
    if per_page <= 0 {
        return 0;
    }
    total.saturating_add(per_page - 1) / per_page
}

fn offset(page: i32, per_page: i32) -> i32 {
    page.saturating_mul(per_page)
}
```

```console
$ cargo-vouch examples/dogfood/pagination_fixed.rs
✅ VERIFIED  `page_count`  panic-free for Vec≤3, |val|≤1000.
✅ VERIFIED  `offset`  panic-free for Vec≤3, |val|≤1000.
✅ VERIFIED  `clamp_page`  panic-free for Vec≤3, |val|≤1000.
```

A passing test suite says the cases you tried work. A VERIFIED verdict says no input within
the bounds can make the function panic.

## Summary

Of the 14 functions, cargo-vouch found four reachable panics that tests with typical inputs
miss (two divisions by zero and two `unwrap` calls on an empty slice), reported all eight
extreme-only overflows as UNGUARDED, proved the defensively written function panic-free, and
returned INCONCLUSIVE for `spread`, which is too slow to verify at default bounds.
