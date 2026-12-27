use crate::LongestProcessingTime;
use crate::best_fit::collect_bins;
use crate::packing::{Bins, descending};

/// Estimate the bin count with Best Fit Decreasing, round it up to a multiple,
/// then balance loads using Longest Processing Time first.
/// Empty bins are omitted. A zero multiple returns `None`.
///
/// ```
/// assert_eq!(seqpack::pack(&[4, 3, 2, 1], 5, 2), Some(vec![vec![0, 3], vec![1, 2]]));
/// ```
pub fn pack(lengths: &[usize], capacity: usize, multiple: usize) -> Option<Bins> {
    if multiple == 0 {
        return None;
    }
    let indices = descending(lengths);
    let tight = collect_bins(lengths, indices.iter().copied(), capacity, usize::MAX);
    rebalance(lengths, capacity, multiple, usize::MAX, tight, |n| {
        Some(LongestProcessingTime.spread(lengths, &indices, n))
    })
}

/// Retry token overflows with larger aligned targets. Keep the initial
/// placement if a balancer exceeds the per-bin sequence limit.
pub(crate) fn rebalance(
    lengths: &[usize],
    capacity: usize,
    multiple: usize,
    max_sequences: usize,
    initial: Bins,
    mut balance: impl FnMut(usize) -> Option<Bins>,
) -> Option<Bins> {
    if initial.is_empty() {
        return Some(initial);
    }
    let mut n = initial.len().div_ceil(multiple).saturating_mul(multiple);
    loop {
        let bins = balance(n)?;
        // A balancer can keep assigning zero-length items to the same bin
        // regardless of the target count. Avoid retrying up to N times.
        if max_sequences < lengths.len() && bins.iter().any(|b| b.len() > max_sequences) {
            return Some(initial);
        }
        if bins.iter().all(|b| {
            b.len() == 1 || b.iter().map(|&i| lengths[i] as u128).sum::<u128>() <= capacity as u128
        }) {
            return Some(bins);
        }
        if n == initial.len() || n >= lengths.len() {
            return Some(initial);
        }
        n = n.saturating_add(multiple);
    }
}
