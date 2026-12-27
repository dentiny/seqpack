use seqpack::{BalancingPolicy, Bins, FirstFit, KarmarkarKarp, Packer};
use std::cmp::Reverse;

// Small-input oracle: keep every empty bin, recompute loads from indices,
// and sort the whole queue at every step instead of maintaining a heap.
fn dense(lengths: &[usize], k: usize, equal_size: bool) -> Bins {
    let load = |bin: &[usize]| bin.iter().map(|&i| lengths[i]).sum::<usize>();
    let sort = |bins: &mut Bins| {
        bins.sort_by_cached_key(|bin| Reverse((load(bin), bin.len(), bin.clone())));
    };
    let mut order: Vec<_> = (0..lengths.len()).collect();
    order.sort_by_key(|&i| lengths[i]);
    let mut states = Vec::new();
    for chunk in order.chunks(if equal_size { k } else { 1 }) {
        let mut bins = vec![vec![]; k];
        for (bin, &i) in bins.iter_mut().zip(chunk) {
            bin.push(i);
        }
        sort(&mut bins);
        states.push(bins);
    }
    while states.len() > 1 {
        states.sort_by_cached_key(|bins| {
            let max = load(&bins[0]);
            (
                max - load(&bins[k - 1]),
                max,
                bins[0].len(),
                bins[0].clone(),
            )
        });
        let mut left = states.pop().unwrap();
        let right = states.pop().unwrap();
        for (bin, partner) in left.iter_mut().zip(right.into_iter().rev()) {
            bin.extend(partner);
        }
        sort(&mut left);
        states.push(left);
    }
    states.pop().unwrap()
}

#[test]
fn compare_with_dense_differencing() {
    for mut code in 0..3usize.pow(6) {
        let lengths = [(); 6].map(|_| {
            let size = code % 3;
            code /= 3;
            size
        });
        for k in 1..=6 {
            for equal_size in [false, true] {
                let expected = (!equal_size || lengths.len().is_multiple_of(k))
                    .then(|| dense(&lengths, k, equal_size));
                let policy = KarmarkarKarp { equal_size };
                assert_eq!(
                    policy.balance(&lengths, k),
                    expected,
                    "{lengths:?}, {k}, {equal_size}"
                );
            }
        }
    }
}

#[test]
fn sparse_targets_and_large_loads() {
    let policy = KarmarkarKarp::default();
    assert_eq!(policy.balance(&[], 0), None);
    assert_eq!(policy.balance(&[], 3), Some(vec![]));
    assert_eq!(
        policy.balance(&[1, 2], usize::MAX),
        Some(vec![vec![1], vec![0]])
    );
    let equal = KarmarkarKarp { equal_size: true };
    assert_eq!(equal.balance(&[1, 2], usize::MAX), None);
    assert_eq!(equal.balance(&[], 3), Some(vec![]));
    for mode in [policy, equal] {
        let bins = mode.balance(&[usize::MAX; 4], 2).unwrap();
        assert!(bins.iter().all(|bin| bin.len() == 2));
        let mut all = bins.concat();
        all.sort_unstable();
        assert_eq!(all, [0, 1, 2, 3]);
    }
}

#[test]
fn compose_with_capacity_checks() {
    let packer = Packer::new(FirstFit)
        .with_balancer(KarmarkarKarp { equal_size: true })
        .with_capacity(10);
    let lengths = [6, 4, 7, 3];
    let bins = packer.pack(&lengths).unwrap();
    assert_eq!(bins.len(), 2);
    for bin in bins {
        assert_eq!(bin.iter().map(|&i| lengths[i]).sum::<usize>(), 10);
    }
    assert_eq!(packer.pack(&[6, 4, 7]), None);
}

#[test]
fn multi_level_merges_match_dense_partitions() {
    let lengths: Vec<_> = (0..96).map(|i| ((i * 31) ^ (i * i)) % 97).collect();
    for k in [2, 3, 4, 6, 8, 12, 16, 24, 32, 48] {
        for equal_size in [false, true] {
            let policy = KarmarkarKarp { equal_size };
            assert_eq!(
                policy.balance(&lengths, k).unwrap(),
                dense(&lengths, k, equal_size)
            );
        }
    }
}
