use seqpack::{BestFit, FirstFit, NextFit, NextFitDecreasing, PackingPolicy};

#[test]
fn next_fit_never_reopens_a_closed_bin() {
    let lengths = [6, 7, 4, 6, 0, 11, 0, 2];
    let expected = vec![vec![0], vec![1], vec![2, 3, 4], vec![5], vec![6, 7]];
    assert_eq!(NextFit.pack(&lengths, 10), expected);
    assert_eq!(NextFit.bin_count(&lengths, 10), expected.len());
}

#[test]
fn next_fit_decreasing_keeps_ties_stable_and_closed_bins_closed() {
    let lengths = [3, 7, 4, 6, 3];
    // The first 3 would fit beside 7, but the current bin contains 6 and 4.
    let expected = vec![vec![1], vec![3, 2], vec![0, 4]];
    assert_eq!(NextFitDecreasing.pack(&lengths, 10), expected);
    assert_eq!(NextFitDecreasing.bin_count(&lengths, 10), expected.len());
}

#[test]
fn first_fit_preserves_arrival_order() {
    let policy: &dyn PackingPolicy = &FirstFit;
    let lengths = [4, 3, 6, 7];
    assert_eq!(
        policy.pack(&lengths, 10),
        vec![vec![0, 1], vec![2], vec![3]]
    );
    assert_eq!(policy.bin_count(&lengths, 10), 3);
}

#[test]
fn decreasing_order_retains_original_indices() {
    let lengths = [4, 3, 6, 7];
    let policy = seqpack::FirstFitDecreasing;
    assert_eq!(policy.pack(&lengths, 10), vec![vec![3, 1], vec![2, 0]]);
    assert_eq!(policy.bin_count(&lengths, 10), 2);
}

#[test]
fn best_fit_preserves_order_and_prefers_exact_fits() {
    let lengths = [4, 7, 3, 6];
    // Both bins can fit 3. Choosing the second leaves exactly 6 in the first.
    assert_eq!(BestFit.pack(&lengths, 10), vec![vec![0, 3], vec![1, 2]]);
    assert_eq!(BestFit.bin_count(&lengths, 10), 2);
    assert_eq!(BestFit.pack(&[6, 6, 4], 10), vec![vec![0, 2], vec![1]]);
}

#[test]
fn best_fit_decreasing_prefers_tighter_later_bin() {
    let lengths = [8, 6, 3, 1];
    let policy = seqpack::BestFitDecreasing;
    assert_eq!(policy.pack(&lengths, 10), vec![vec![0], vec![1, 2, 3]]);
    assert_eq!(policy.bin_count(&lengths, 10), 2);
}

#[test]
fn lpt_balances_by_token_load() {
    use seqpack::{BalancingPolicy, LongestProcessingTime};
    let policy: &dyn BalancingPolicy = &LongestProcessingTime;
    let lengths = [3, 8, 7, 6, 5, 4];
    assert_eq!(
        policy.balance(&lengths, 3),
        Some(vec![vec![1, 0], vec![2, 5], vec![3, 4]])
    );
    assert_eq!(policy.balance(&lengths, 0), None);
    assert_eq!(policy.balance(&[], 3), Some(vec![]));
    assert_eq!(policy.balance(&[1, 1], 3), Some(vec![vec![0], vec![1]]));
}
