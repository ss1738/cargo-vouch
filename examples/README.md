# Examples

Input files used by the documentation and for manual testing. Each file is a plain Rust
source file that cargo-vouch can verify directly:

```bash
cargo-vouch examples/basic/06_find_max.rs
cargo-vouch examples/dogfood/pagination.rs examples/dogfood/geometry.rs
```

| Folder | Contents |
|---|---|
| `basic/` | Twelve small functions over `Vec<i32>`, some with seeded bugs. `manifest.json` lists which ones and why. |
| `dogfood/` | Realistic helper modules (pagination, geometry, statistics) and a fixed version of the pagination module. Results are in [RESULTS.md](../RESULTS.md). `stats_spread.rs` is deliberately too slow to verify at default bounds. |
| `iterators/` | Iterator chains: `map`, `filter`, `fold`, `scan`, `enumerate`, `max_by_key`. |
| `mixed/` | Ten functions across scalar, tuple, slice, `Option`, and loop shapes. `04_factorial.rs` is INCONCLUSIVE at the default unwind depth. |
| `multi/` | Functions with several collection parameters, and a file whose functions call each other. |
| `prove/` | Inputs for `--prove`. `manifest.json` lists each property and the expected result. |
| `realworld/` | Unmodified functions from the `roman` and `levenshtein` crates. See [REAL_WORLD_VALIDATION.md](../REAL_WORLD_VALIDATION.md). |
| `slices/` | `&[i32]` and `&mut [i32]` parameters. |
| `tuples/` | Tuple parameters and tuple return values. |
