use std::collections::HashMap;
fn main() {
    let mut m: HashMap<i64, i64> = HashMap::new();
    for i in 0..std::hint::black_box(2_000_000i64) { *m.entry(i % 50000).or_insert(0) += i; }
    let mut total = 0i64;
    for (_, v) in &m { total += v % 1000; }
    println!("{}", total);
}
