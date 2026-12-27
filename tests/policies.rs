use seqpack::{FirstFit, PackingPolicy};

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
fn best_fit_prefers_tighter_later_bin() {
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
