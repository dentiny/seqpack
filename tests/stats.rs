use seqpack::{BalancingPolicy, FirstFit, KarmarkarKarp, NextFit, PackingPolicy, PackingStats};

#[test]
fn compare_placements_for_the_same_input() {
    let lengths = [6, 7, 4];
    let first = PackingStats::from_bins(&lengths, &FirstFit.pack(&lengths, 10), 10).unwrap();
    let next = PackingStats::from_bins(&lengths, &NextFit.pack(&lengths, 10), 10).unwrap();
    assert_eq!((first.bin_count, next.bin_count), (2, 3));
    assert_eq!((first.padding_tokens, next.padding_tokens), (3, 13));
    for stats in [first, next] {
        assert_eq!(stats.sequence_count, 3);
        assert_eq!(stats.total_tokens, 17);
        assert_eq!(stats.overflow_tokens, 0);
    }
}

#[test]
fn overflow_cannot_cancel_padding_in_other_bins() {
    let stats = PackingStats::from_bins(&[12, 6], &[vec![0], vec![1]], 10).unwrap();
    assert_eq!(stats.total_tokens, 18);
    assert_eq!(stats.overflow_tokens, 2);
    assert_eq!(stats.padding_tokens, 4);
    assert_eq!(stats.utilization(), Some(0.8));
    assert_eq!(stats.load_spread(), 6);
}

#[test]
fn no_slots_and_empty_bins() {
    let empty = PackingStats::from_bins(&[], &[], 10).unwrap();
    assert_eq!(empty.utilization(), None);
    assert_eq!(empty.load_spread(), 0);
    let zero = PackingStats::from_bins(&[0, 2], &[vec![0], vec![1]], 0).unwrap();
    assert_eq!(zero.utilization(), None);
    assert_eq!(zero.overflow_tokens, 2);
    let sparse = PackingStats::from_bins(&[2], &[vec![], vec![0]], 4).unwrap();
    assert_eq!(sparse.min_load, 0);
    assert_eq!(sparse.padding_tokens, 6);
    assert_eq!(sparse.utilization(), Some(0.25));
}

#[test]
fn count_only_supplied_indices_and_reject_out_of_bounds() {
    let lengths = [1, 7, 8];
    let stats = PackingStats::from_bins(&lengths, &[vec![1, 1]], 14).unwrap();
    assert_eq!(stats.sequence_count, 2);
    assert_eq!(stats.total_tokens, 14);
    assert_eq!(stats.utilization(), Some(1.0));
    assert_eq!(PackingStats::from_bins(&lengths, &[vec![3]], 14), None);
}

#[test]
fn balance_loads_wider_than_usize() {
    let lengths = [usize::MAX; 4];
    let bins = KarmarkarKarp::default().balance(&lengths, 2).unwrap();
    let stats = PackingStats::from_bins(&lengths, &bins, usize::MAX).unwrap();
    assert_eq!(stats.total_tokens, 4 * usize::MAX as u128);
    assert_eq!(stats.overflow_tokens, 2 * usize::MAX as u128);
    assert_eq!(stats.max_load, 2 * usize::MAX as u128);
    assert_eq!(stats.load_spread(), 0);
}
