// Smallest sample. Kept apart from stats.rs for the same reason as stats_max.rs.
fn minimum(xs: &[i32]) -> i32 {
    *xs.iter().min().unwrap()
}
