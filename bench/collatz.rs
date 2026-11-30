fn main() {
    let (mut best, mut best_n) = (0i64, 0i64);
    for start in 1..std::hint::black_box(3_000_000i64) {
        let mut n = start; let mut steps = 0i64;
        while n != 1 { if n % 2 == 0 { n /= 2 } else { n = 3*n+1 } steps += 1; }
        if steps > best { best = steps; best_n = start; }
    }
    println!("{} {}", best_n, best);
}
