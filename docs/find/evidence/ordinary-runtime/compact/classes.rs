// Standalone diagnostic linked to the vendored globset library.
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use std::{hint::black_box, time::Instant};

fn compile() -> GlobSet {
    let mut set = GlobSetBuilder::new();
    for rule in ["**/[._]*.s[a-w][a-z]", "**/[._]s[a-w][a-z]", "**/[a-z][0-9]*.log"] {
        set.add(GlobBuilder::new(rule).literal_separator(true).build().unwrap());
    }
    set.build().unwrap()
}

fn main() {
    let paths = [
        "dir/.file.swp",
        "deep/tree/_saz",
        "normal.rs",
        ".text.szz",
        "nested/a1x.log",
        "folder/.name/x.swp",
        "data.bin",
        "text/é.rs",
    ];
    let matcher = compile();
    assert_eq!(
        paths.map(|path| matcher.matches(path)),
        [vec![0], vec![1], vec![], vec![], vec![2], vec![], vec![], vec![]]
    );
    let start = Instant::now();
    for _ in 0..1000 {
        black_box(compile());
    }
    let build = start.elapsed().as_nanos() / 1000;
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..100000 {
        for path in paths {
            count += usize::from(matcher.is_match(black_box(path)));
        }
    }
    let query = start.elapsed().as_nanos() / 800000;
    assert_eq!(count, 300000);
    println!("{build} {query} {count}");
}
