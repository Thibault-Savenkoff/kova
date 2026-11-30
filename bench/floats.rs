fn main() {
    let (mut sum, mut x) = (0.0f64, 0.0f64);
    for _ in 0..std::hint::black_box(50_000_000) { x += 0.001; sum = sum + x * x - x / 3.0; }
    println!("{}", sum.round());
}
