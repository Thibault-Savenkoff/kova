fn main() {
    let mut l: Vec<i64> = Vec::new();
    for i in 0..std::hint::black_box(5_000_000i64) { l.push(i % 1000); }
    let mut total = 0i64;
    for _ in 0..20 { for i in 0..l.len() { total += l[i]; } }
    println!("{}", total);
}
