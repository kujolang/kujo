#[cfg(feature = "unsync")]
use bbtree::unsync::BBTreeMap;
#[cfg(not(feature = "unsync"))]
use bbtree::BBTreeMap;
use std::{hint::black_box, time::Instant};

fn report(op: &str, start: Instant, count: usize) {
    let ns = start.elapsed().as_nanos() as f64 / count as f64;
    println!("{op} {ns} ns/op {count}");
}

fn run_case<K: Ord + Clone + 'static>(n: usize, strings: bool, key: impl Fn(usize) -> K) {
    println!("strings {strings} size {n}");
    let mut hits = Vec::with_capacity(n);
    let mut misses = Vec::with_capacity(n);
    for i in 0..n {
        let k = (i * 48271) % n;
        hits.push(key(k * 2));
        misses.push(key(k * 2 + 1));
    }
    #[cfg(not(feature = "unsync"))]
    let tree = BBTreeMap::new();
    #[cfg(feature = "unsync")]
    let mut tree = BBTreeMap::new();
    let t = Instant::now();
    for (i, k) in hits.iter().enumerate() {
        #[cfg(feature = "unsync")]
        assert!(tree.insert(k.clone(), i).is_none());
        #[cfg(not(feature = "unsync"))]
        assert!(tree.insert(k.clone(), i).is_ok());
    }
    report("insert", t, n);
    let t = Instant::now();
    for (i, k) in hits.iter().enumerate() {
        #[cfg(feature = "unsync")]
        let result = tree.get(k).copied();
        #[cfg(not(feature = "unsync"))]
        let result = tree.get_copied(k);
        assert_eq!(result, Some(i));
    }
    report("hit", t, n);
    let t = Instant::now();
    for k in &misses {
        #[cfg(feature = "unsync")]
        let result = tree.get(k).copied();
        #[cfg(not(feature = "unsync"))]
        let result = tree.get_copied(k);
        assert_eq!(result, None);
    }
    report("miss", t, n);
    let t = Instant::now();
    for i in (0..n).step_by(8) {
        #[cfg(feature = "unsync")]
        let batch = black_box(
            tree.get_many(std::array::from_fn::<_, 8, _>(|j| &hits[i + j])).map(|v| v.copied()),
        );
        #[cfg(not(feature = "unsync"))]
        let batch =
            black_box(tree.get_many_copied(std::array::from_fn::<_, 8, _>(|j| &hits[i + j])));
        assert_eq!((batch[0], batch[7]), (Some(i), Some(i + 7)));
    }
    report("batch", t, n);
    let t = Instant::now();
    for i in (0..n).step_by(64) {
        #[cfg(feature = "unsync")]
        let rows: Vec<_> =
            tree.range::<K, _>(&hits[i]..).take(64).map(|(k, v)| (k.clone(), *v)).collect();
        #[cfg(not(feature = "unsync"))]
        let rows: Vec<_> = tree.range_cloned::<K, _>(&hits[i]..).take(64).collect();
        assert_eq!(black_box(&rows)[0].1, i);
        assert!(rows.len() <= 64);
    }
    report("scan64", t, n / 64);
    let t = Instant::now();
    for k in &hits {
        black_box(tree.remove(k));
    }
    report("delete", t, n);
    assert!(tree.is_empty());
}

fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    assert!((64..=1_000_000).contains(&n) && n.is_multiple_of(64));
    run_case(n, false, |k| k as u64);
    run_case(n, true, |k| format!("key-{k}"));
}
