use seqpack::{
    BalancingPolicy, BestFitDecreasing, Bins, FirstFit, FirstFitDecreasing, Packer, PackingPolicy,
};

#[test]
fn settings_and_boundaries() {
    let builder = Packer::new(FirstFit);
    assert_eq!(builder.pack(&[1]), None);
    let packer = builder.with_capacity(0);
    assert_eq!(packer.with_multiple(0).pack(&[]), None);
    assert_eq!(packer.pack(&[]), Some(vec![]));
    assert_eq!(packer.pack(&[9, 0, 0]), Some(vec![vec![0], vec![1, 2]]));
    assert_eq!(
        packer.with_multiple(usize::MAX).pack(&[1, 1]),
        Some(vec![vec![0], vec![1]])
    );
}

struct Singletons;

impl PackingPolicy for Singletons {
    fn pack(&self, lengths: &[usize], _: usize) -> Bins {
        (0..lengths.len()).map(|i| vec![i]).collect()
    }
}

struct RoundRobin;

impl BalancingPolicy for RoundRobin {
    fn balance(&self, lengths: &[usize], count: usize) -> Option<Bins> {
        if count == 0 {
            return None;
        }
        Some(
            (0..count.min(lengths.len()))
                .map(|i| (i..lengths.len()).step_by(count).collect())
                .collect(),
        )
    }
}

#[test]
fn custom_policies_control_count_and_assignment() {
    let lengths = [2, 4, 1, 3];
    let packer = Packer::new(Singletons)
        .with_capacity(10)
        .with_balancer(RoundRobin);
    assert_eq!(
        packer.pack(&lengths),
        Some(vec![vec![0], vec![1], vec![2], vec![3]])
    );
    let packer = Packer::new(FirstFit)
        .with_capacity(10)
        .with_multiple(2)
        .with_balancer(RoundRobin);
    assert_eq!(packer.pack(&lengths), Some(vec![vec![0, 2], vec![1, 3]]));
}

#[test]
fn retry_overfull_rounded_target_and_fall_back_when_aligned() {
    let lengths = [6, 1, 6, 1, 6, 1];
    let packer = Packer::new(FirstFit)
        .with_balancer(RoundRobin)
        .with_capacity(10)
        .with_multiple(2);
    // Three initial bins round up to four, where indices 0 and 4 collide.
    // The second attempt uses six bins.
    assert_eq!(packer.pack(&lengths), Some(Singletons.pack(&lengths, 10)));
    let lengths = [6, 4, 6, 4];
    assert_eq!(packer.pack(&lengths), Some(vec![vec![0, 1], vec![2, 3]]));
}

#[test]
fn compare_lpt_combinations_with_default_and_alternate_placements() {
    let lengths = [4, 3, 6, 7];
    let ff = Packer::new(FirstFit).with_capacity(10);
    let ffd = Packer::new(FirstFitDecreasing).with_capacity(10);
    assert_eq!(ff.pack(&lengths).unwrap().len(), 3);
    assert_eq!(ffd.pack(&lengths).unwrap().len(), 2);
    let bfd = Packer::new(BestFitDecreasing).with_capacity(6);
    let tight = [3, 3, 2, 2, 2];
    assert_eq!(bfd.pack(&tight), Some(BestFitDecreasing.pack(&tight, 6)));
}

#[test]
fn sequence_limit_survives_balancer_changes_and_alignment() {
    let packer = Packer::new(FirstFit)
        .with_capacity(10)
        .with_max_sequences_per_bin(2)
        .with_multiple(2)
        .with_balancer(RoundRobin);
    // Three initial bins round up to four. The balancer receives that target.
    assert_eq!(
        packer.pack(&[1; 6]),
        Some(vec![vec![0, 4], vec![1, 5], vec![2], vec![3]])
    );
    assert_eq!(packer.with_max_sequences_per_bin(0).pack(&[]), None);
}

#[test]
fn count_violations_fall_back_to_limited_placement() {
    // LPT always picks the same bin when all loads are zero.
    let packer = Packer::new(FirstFit)
        .with_capacity(0)
        .with_max_sequences_per_bin(2);
    assert_eq!(packer.pack(&[0; 4]), Some(vec![vec![0, 1], vec![2, 3]]));
}

#[test]
fn custom_policy_inherits_chunking() {
    struct OneBin;
    impl PackingPolicy for OneBin {
        fn pack(&self, lengths: &[usize], _: usize) -> Bins {
            vec![(0..lengths.len()).collect()]
        }
    }
    assert_eq!(
        OneBin.pack_with_limit(&[1; 5], 10, 2),
        Some(vec![vec![0, 1], vec![2, 3], vec![4]])
    );
    assert_eq!(OneBin.pack_with_limit(&[1; 5], 10, 0), None);
}

#[test]
fn sequence_limit_takes_priority_over_rounded_target() {
    let packer = Packer::new(FirstFit)
        .with_capacity(8)
        .with_max_sequences_per_bin(2)
        .with_multiple(2);
    // With six zeros LPT overfills a single bin even at the rounded target of four.
    assert_eq!(
        packer.pack(&[0; 6]),
        Some(vec![vec![0, 1], vec![2, 3], vec![4, 5]])
    );
}
