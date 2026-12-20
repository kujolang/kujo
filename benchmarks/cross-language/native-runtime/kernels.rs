use std::{collections::HashMap, hint::black_box, time::Instant};
const RECORDS: [&str; 4] =
    ["GET /index 200", "GET /search 404", "POST /login 200", "PUT /item 403"];

fn fib(n: i64) -> i64 {
    if n < 2 {
        n
    } else {
        fib(n - 1) + fib(n - 2)
    }
}
fn step(x: i64, i: i64) -> i64 {
    (x * 13 + i) % 65521
}

fn measure(name: &str, f: impl FnOnce() -> i64) {
    let start = Instant::now();
    let result = black_box(f());
    let elapsed = start.elapsed().as_nanos();
    println!("{name} {result} {elapsed}");
}
fn main() {
    let params: Vec<i64> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    for _ in 0..params[0] {
        let [_, n, depth, seed, count] =
            black_box(<[i64; 5]>::try_from(params.as_slice()).unwrap());
        measure("arithmetic", || {
            let mut x = seed;
            for i in 0..n {
                x = (x * 31 + i) % 1000003;
            }
            x
        });
        measure("recursion", || fib(depth));
        measure("calls", || {
            let mut x = seed;
            for i in 0..count {
                x = step(x, i);
            }
            x
        });
        measure("arrays", || {
            let mut a = [seed, 1, 2, 3, 4, 5, 6, 7];
            let mut total = 0;
            for i in 0..count {
                let value = &mut a[(i % 8) as usize];
                *value = (*value + i) % 65521;
                total += *value;
            }
            total
        });
        measure("dictionaries", || {
            let keys = ["red", "green", "blue", "white"];
            let mut counts =
                HashMap::from([("red", seed), ("green", 1), ("blue", 2), ("white", 3)]);
            let mut total = 0;
            for i in 0..count {
                let value = counts.get_mut(keys[(i % 4) as usize]).unwrap();
                *value = (*value + i) % 65521;
                total += *value;
            }
            total
        });
        measure("strings", || {
            let mut total = seed;
            for i in 0..count {
                let record = RECORDS[((i + seed) % 4) as usize];
                total += record.len() as i64 + i64::from(record.contains("200"));
            }
            total
        });
        measure("json", || {
            let mut total = seed;
            for i in 0..count {
                total += format!("[{i},{seed},{total}]").len() as i64;
            }
            total
        });
        measure("log_report", || {
            let mut totals = HashMap::from([("200", seed), ("404", 0), ("403", 0)]);
            for i in 0..count {
                let mut parts = RECORDS[(i % 4) as usize].split(' ');
                let path = parts.nth(1).unwrap();
                *totals.get_mut(parts.next().unwrap()).unwrap() += path.len() as i64;
            }
            totals["200"] * 7 + totals["404"] * 3 + totals["403"]
        });
    }
}
