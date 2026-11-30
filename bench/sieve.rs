fn main() {
    let n: usize = std::hint::black_box(20_000_000);
    let mut flags: Vec<bool> = Vec::new();
    for _ in 0..=n { flags.push(true); }
    let mut count = 0;
    for i in 2..=n {
        if flags[i] { count += 1; let mut j = i * i; while j <= n { flags[j] = false; j += i; } }
    }
    println!("{}", count);
}
