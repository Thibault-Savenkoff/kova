struct P { x: i64, v: i64 }
fn main() {
    let mut ps: Vec<P> = Vec::new();
    for i in 0..std::hint::black_box(1_000_000i64) { ps.push(P { x: i, v: i % 7 }); }
    for _ in 0..30 { for i in 0..ps.len() { ps[i].x = ps[i].x + ps[i].v; } }
    let mut total = 0i64;
    for p in &ps { total += p.x; }
    println!("{}", total);
}
