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
    let tight = collect_bins(lengths, indices.iter().copied(), capacity);
    rebalance(lengths, capacity, multiple, tight, |n| {
        Some(LongestProcessingTime.spread(lengths, &indices, n))
    })
}

/// Try aligned bin counts until the placement fits. If the initial count
/// already aligned or no more bins can help, keep the original placement.
pub(crate) fn rebalance(
    lengths: &[usize],
    capacity: usize,
    multiple: usize,
    initial: Bins,
    mut balance: impl FnMut(usize) -> Option<Bins>,
) -> Option<Bins> {
    if initial.is_empty() {
        return Some(initial);
    }
    let mut n = initial.len().div_ceil(multiple).saturating_mul(multiple);
    loop {
        let bins = balance(n)?;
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
