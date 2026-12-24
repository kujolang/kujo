//! Stable parallel distribution over private packed buffers. All writes are
//! through disjoint safe slices, with no observable mutation on a guard miss.
use super::{Action, Key};
use rayon::prelude::*;
use std::sync::OnceLock;

const MAX_BINS: usize = 4096;
const MIN_ITEMS: usize = 131072;
const MAX_ITEMS: usize = 4194304;

fn pool() -> Option<&'static rayon::ThreadPool> {
    static POOL: OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();
    POOL.get_or_init(|| {
        let cpus = std::thread::available_parallelism().ok()?.get();
        let requested = std::env::var("RAYON_NUM_THREADS")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .unwrap_or(cpus);
        let threads = cpus.min(requested).min(6);
        if threads < 2 {
            return None;
        }
        rayon::ThreadPoolBuilder::new().num_threads(threads).build().ok()
    })
    .as_ref()
}

pub(super) fn run(
    input: &[u32],
    left: &mut [u32],
    right: &mut [u32],
    first: Key,
    action: Action,
) -> Option<(i64, i64, i64, i64)> {
    if !(MIN_ITEMS..=MAX_ITEMS).contains(&input.len()) {
        return None;
    }
    let bins = usize::try_from(first.modulus.d).ok()?;
    if bins > MAX_BINS {
        return None;
    }
    let left = left.get_mut(..bins)?;
    let pool = pool()?;
    let block = input.len().div_ceil(pool.current_num_threads());
    let last = *input.last()?;
    let k = first.digit(last);
    let aux = match action {
        Action::Count(second, ..) => {
            let other = usize::try_from(second.modulus.d).ok()?;
            if other > MAX_BINS {
                return None;
            }
            let right = right.get_mut(..other)?;
            let max = u32::MAX - input.len() as u32;
            if left.iter().chain(right.iter()).any(|&v| v > max) {
                return None;
            }
            let partials: Vec<_> = pool.install(|| {
                input
                    .par_chunks(block)
                    .map(|chunk| {
                        let mut a = vec![0u32; bins];
                        let mut b = vec![0u32; other];
                        for &v in chunk {
                            a[first.digit(v)] += 1;
                            b[second.digit(v)] += 1;
                        }
                        (a, b)
                    })
                    .collect()
            });
            for (a, b) in partials {
                for (dst, n) in left.iter_mut().zip(a) {
                    *dst += n;
                }
                for (dst, n) in right.iter_mut().zip(b) {
                    *dst += n;
                }
            }
            second.digit(last) as i64
        }
        Action::Scatter(..) => {
            pool.install(|| scatter(input, right, left, block, first))?;
            i64::from(left[k]) - 1
        }
    };
    Some((input.len() as i64, i64::from(last), k as i64, aux))
}

fn scatter(input: &[u32], out: &mut [u32], pos: &mut [u32], block: usize, key: Key) -> Option<()> {
    let n = pos.len();
    // Allocate each worker a consecutive section of each output bucket in
    // input order. The count pass uses the same immutable input and key.
    let mut starts: Vec<Vec<u32>> = input
        .par_chunks(block)
        .map(|chunk| {
            let mut count = vec![0; n];
            for &v in chunk {
                count[key.digit(v)] += 1;
            }
            count
        })
        .collect();
    let mut ends = pos.to_vec();
    for row in &mut starts {
        for (offset, count) in ends.iter_mut().zip(row) {
            let next = offset.checked_add(*count)?;
            *count = *offset;
            *offset = next;
        }
    }
    // A user can supply overlapping, unsorted or invalid offsets. These
    // require sequential writes and ordinary error handling.
    if ends.iter().zip(&pos[1..]).any(|(end, start)| end > start)
        || *ends.last()? as usize > out.len()
    {
        return None;
    }
    let mut groups: Vec<Vec<&mut [u32]>> =
        (0..starts.len()).map(|_| Vec::with_capacity(n)).collect();
    let mut tail = out;
    let mut written = 0;
    for i in 0..n {
        tail = &mut tail[(pos[i] - written) as usize..];
        for (j, g) in groups.iter_mut().enumerate() {
            let len = starts.get(j + 1).unwrap_or(&ends)[i] - starts[j][i];
            let (dst, rest) = tail.split_at_mut(len as usize);
            g.push(dst);
            tail = rest;
        }
        written = ends[i];
    }
    input.par_chunks(block).zip(groups).for_each(|(chunk, mut group)| {
        for &v in chunk {
            let dst = &mut group[key.digit(v)];
            let (head, tail) = std::mem::take(dst).split_first_mut().expect("counted bucket");
            *head = v;
            *dst = tail;
        }
    });
    pos.copy_from_slice(&ends);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::super::Divider;
    use super::*;

    fn key(d: i64, m: i64) -> Key {
        Key { slot: 0, divisor: Divider::new(d), modulus: Divider::new(m) }
    }

    #[test]
    fn distribution_is_stable_with_gaps_and_empty_groups() {
        let k = key(3, 5);
        let data = [4, 61, 17, 32, 19, 46, 7, 6, 16, 5, 7, u32::MAX];
        for block in [1, 2, 3, 7, 12, 24] {
            let mut output = [999; 75];
            let mut offsets = [1, 16, 31, 46, 61];
            let mut expected = output;
            let mut positions = offsets;
            for &v in &data {
                let p = &mut positions[((v / 3) % 5) as usize];
                expected[*p as usize] = v;
                *p += 1;
            }
            scatter(&data, &mut output, &mut offsets, block, k).unwrap();
            assert_eq!(output, expected);
            assert_eq!(offsets, positions);
        }
    }

    #[test]
    fn invalid_offsets_leave_both_buffers_untouched() {
        for mut offsets in [[0, 1], [0, 3], [2, 1], [u32::MAX, 0]] {
            let before = offsets;
            let mut out = [77; 4];
            assert!(scatter(&[2, 3, 4, 5], &mut out, &mut offsets, 2, key(1, 2)).is_none());
            assert_eq!(out, [77; 4]);
            assert_eq!(offsets, before);
        }
    }

    #[test]
    fn parallel_histograms_include_initial_counts_and_resume_at_correct_index() {
        if pool().is_none() {
            return;
        }
        let items = (0..MIN_ITEMS as u32 + 13).map(|x| x.wrapping_mul(91919)).collect::<Vec<_>>();
        let mut x = [1; 11];
        let mut y = [8; 7];
        let mut expected = (x, y);
        for &v in &items {
            expected.0[(v % 11) as usize] += 1;
            expected.1[((v / 11) % 7) as usize] += 1;
        }
        let last = i64::from(*items.last().unwrap());
        let action = Action::Count(key(11, 7), 1, 2);
        assert_eq!(
            run(&items, &mut x, &mut y, key(1, 11), action),
            Some((items.len() as i64, last, last % 11, last / 11 % 7))
        );
        assert_eq!((x, y), expected);
        y[0] = u32::MAX;
        let before = (x, y);
        assert!(run(&items, &mut x, &mut y, key(1, 11), action).is_none());
        assert_eq!((x, y), before);
    }
}
