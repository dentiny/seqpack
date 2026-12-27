use seqpack::{
    BestFit, BestFitDecreasing, FirstFit, FirstFitDecreasing, NextFit, NextFitDecreasing,
    PackingPolicy, pack,
};

#[test]
fn stable_placement() {
    let lengths = [7, 6, 4, 2];
    assert_eq!(FirstFit.pack(&lengths, 10), vec![vec![0, 3], vec![1, 2]]);
    let lengths = [6, 5, 3, 2];
    assert_eq!(
        BestFitDecreasing.pack(&lengths, 8),
        vec![vec![0, 3], vec![1, 2]]
    );
    assert_eq!(
        FirstFitDecreasing.pack(&[4, 4, 2, 2], 6),
        vec![vec![0, 2], vec![1, 3]]
    );
}

#[test]
fn boundaries() {
    let policies: [&dyn PackingPolicy; 6] = [
        &FirstFit,
        &FirstFitDecreasing,
        &BestFit,
        &BestFitDecreasing,
        &NextFit,
        &NextFitDecreasing,
    ];
    for policy in policies {
        assert_eq!(policy.bin_count(&[], 0), 0);
        assert_eq!(policy.pack_with_limit(&[], 10, 0), None);
        assert_eq!(policy.pack_with_limit(&[1], 10, 0), None);
        assert_eq!(policy.pack_with_limit(&[], 0, 1), Some(vec![]));
        assert_eq!(
            policy.pack_with_limit(&[usize::MAX, 0, 0], usize::MAX, 2),
            Some(vec![vec![0, 1], vec![2]])
        );
        assert_eq!(policy.pack(&[9, 0, 0], 0), vec![vec![0], vec![1, 2]]);
        assert_eq!(policy.bin_count(&[usize::MAX, 1], usize::MAX), 2);
    }
    assert_eq!(pack(&[], 0, 0), None);
    assert_eq!(pack(&[1, 1], 2, usize::MAX), Some(vec![vec![0], vec![1]]));
    assert_eq!(
        pack(&[usize::MAX, usize::MAX, 1], usize::MAX, 1)
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn tight_fit_falls_back_to_bfd() {
    // LPT produces 7 and 5, while BFD fits both bins exactly.
    assert_eq!(
        pack(&[3, 3, 2, 2, 2], 6, 2).unwrap(),
        vec![vec![0, 1], vec![2, 3, 4]]
    );
}
