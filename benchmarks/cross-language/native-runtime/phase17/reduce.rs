fn main() {
    let mut args = std::env::args().skip(1).map(|v| v.parse::<i64>().unwrap());
    let n = args.next().unwrap();
    let mut x = args.next().unwrap();
    assert!((0..=50000000).contains(&n) && (0..999983).contains(&x));
    for i in 0..n {
        x = (x * 37 + i * 5) % 999983;
    }
    println!("{x}");
}
