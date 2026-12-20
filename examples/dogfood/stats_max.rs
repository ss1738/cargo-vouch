// Largest sample. `.max().unwrap()` takes about two minutes to verify, so it has its
// own file and cannot use up the time budget of the fast helpers in stats.rs.
fn maximum(xs: &[i32]) -> i32 {
    *xs.iter().max().unwrap()
}
