mod current;
mod previous;

use std::hint::black_box;
use std::time::{Duration, Instant};

fn run(mut matches: impl FnMut(&[u8]) -> bool, names: &[Vec<u8>]) -> (usize, Duration) {
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..128 {
        for name in black_box(names) {
            count += usize::from(matches(black_box(name)));
        }
    }
    (black_box(count), start.elapsed())
}

fn main() {
    let names: Vec<_> = (0..30_000)
        .map(|index| {
            let ext = ["rs", "js", "RS", "rſ", "txt"][index % 5];
            format!("path_component_{}{}.{ext}", index / 10, (index / 5) % 10).into_bytes()
        })
        .collect();
    for source in [r"[05]\.rs$", r"\.[kś]$", r"\.[a-z][a-z]$"] {
        let previous = previous::Suffix::compile(source, false).unwrap();
        let trial = current::Suffix::compile(source, false).unwrap();
        let mut times = [vec![], vec![]];
        for turn in 0..11 {
            let (old, fresh) = if turn % 2 == 0 {
                (
                    run(|name| previous.matches(name), &names),
                    run(|name| trial.matches(name), &names),
                )
            } else {
                let fresh = run(|name| trial.matches(name), &names);
                (run(|name| previous.matches(name), &names), fresh)
            };
            assert_eq!(old.0, fresh.0);
            times[0].push(old.1);
            times[1].push(fresh.1);
        }
        times.iter_mut().for_each(|values| values.sort_unstable());
        println!("{source}: {:?} -> {:?}", times[0][5], times[1][5]);
    }
}

#[test]
fn lowered_classes_preserve_ascii_invalid_bytes_and_unicode() {
    for source in [r"[05]\.rs$", r"\.[kś]$", r"\.[a-z][a-z]$", r"^[^x]$", r"[\x00-\xFF]\z"] {
        for sensitive in [false, true] {
            let Some(trial) = current::Suffix::compile(source, sensitive) else { continue };
            let reference = regex::bytes::RegexBuilder::new(source)
                .dot_matches_new_line(true)
                .case_insensitive(!sensitive)
                .build()
                .unwrap();
            for first in 0..=255u8 {
                for last in 0..=255u8 {
                    for name in [
                        &[last][..],
                        &[first, last][..],
                        &[first, b'.', b'r', last][..],
                        &[first, b'.', last][..],
                    ] {
                        assert_eq!(
                            trial.matches(name),
                            reference.is_match(name),
                            "{source} {name:?}"
                        );
                    }
                }
            }
            for name in ["0.rſ", ".K", ".Ś", "0.ℝṠ", "é", "😀", "ñ\n"] {
                assert_eq!(
                    trial.matches(name.as_bytes()),
                    reference.is_match(name.as_bytes()),
                    "{source} {name}"
                );
            }
        }
    }
}
