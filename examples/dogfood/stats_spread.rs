// `spread` needs `maximum` and `minimum` in the same file, and all three harnesses
// share one Kani run. At default bounds this file does not finish in reasonable time
// and is reported INCONCLUSIVE. It is here as an example of that limit.
fn maximum(xs: &[i32]) -> i32 {
    *xs.iter().max().unwrap()
}

fn minimum(xs: &[i32]) -> i32 {
    *xs.iter().min().unwrap()
}

fn spread(xs: &[i32]) -> i32 {
    maximum(xs) - minimum(xs)
}
