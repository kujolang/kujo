use std::io::{self, Read};
use std::time::Instant;

fn solve<const FIXED: bool>(
    graph: &[Vec<usize>],
    start: usize,
    goal: usize,
    trace: bool,
) -> Vec<usize> {
    let mut parent = vec![usize::MAX; graph.len()];
    let mut queue = if FIXED { vec![usize::MAX; graph.len()] } else { vec![start] };
    parent[start] = start;
    queue[0] = start;
    let (mut head, mut tail) = (0, 1);
    while head < (if FIXED { tail } else { queue.len() }) {
        let u = queue[head];
        head += 1;
        if trace {
            println!("{} {}", u, parent[u]);
        }
        if u == goal {
            let mut route = vec![u];
            let mut at = u;
            while at != start {
                at = parent[at];
                route.push(at);
            }
            route.reverse();
            return route;
        }
        for &v in &graph[u] {
            if parent[v] == usize::MAX {
                parent[v] = u;
                if FIXED {
                    queue[tail] = v;
                    tail += 1;
                } else {
                    queue.push(v);
                }
            }
        }
    }
    Vec::new()
}

fn run<const FIXED: bool>(
    graph: &[Vec<usize>],
    start: usize,
    goal: usize,
    warm: usize,
    count: usize,
) {
    println!("{:?}", solve::<FIXED>(graph, start, goal, true));
    for n in [warm, count] {
        let mut total = 0usize;
        let begin = Instant::now();
        for _ in 0..n {
            let route = solve::<FIXED>(graph, start, goal, false);
            if cfg!(integrity) {
                for v in route {
                    total = (total * 131 + v) % 1000000007;
                }
            } else {
                total += route.len();
            }
        }
        let elapsed = begin.elapsed().as_nanos();
        println!("{} {}", total, elapsed);
    }
}

fn main() {
    let mut data = String::new();
    io::stdin().read_to_string(&mut data).unwrap();
    let mut nums = data.split_whitespace().map(|s| s.parse::<usize>().unwrap());
    let n = nums.next().unwrap();
    let start = nums.next().unwrap();
    let goal = nums.next().unwrap();
    let count = nums.next().unwrap();
    let mut graph = Vec::new();
    for _ in 0..n {
        let degree = nums.next().unwrap();
        let row: Vec<_> = nums.by_ref().take(degree).collect();
        assert_eq!(row.len(), degree);
        graph.push(row);
    }
    assert!(nums.next().is_none());
    let args: Vec<_> = std::env::args().collect();
    let warm = args[1].parse().unwrap();
    match args[2].as_str() {
        "fixed" => run::<true>(&graph, start, goal, warm, count),
        "dynamic" => run::<false>(&graph, start, goal, warm, count),
        _ => panic!("invalid queue"),
    }
}
