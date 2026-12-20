// Numeric summary helpers over a slice of samples.
fn total(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

fn mean(xs: &[i32]) -> i32 {
    xs.iter().sum::<i32>() / xs.len() as i32
}

fn abs_total(xs: &[i32]) -> i32 {
    xs.iter().map(|x| x.abs()).sum()
}
