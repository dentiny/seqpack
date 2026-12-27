use crate::packing::{Algorithm, Bins, collect_bins, order};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn spread(lengths: &[usize], indices: &[usize], n: usize) -> Bins {
    let n = n.min(lengths.len());
    let mut bins = vec![Vec::new(); n];
    let mut heap = BinaryHeap::from_iter((0..n).map(|id| Reverse((0u128, id))));
    for &i in indices {
        let mut lightest = heap.peek_mut().unwrap();
        let Reverse((load, id)) = &mut *lightest;
        bins[*id].push(i);
        *load += lengths[i] as u128;
    }
    bins.retain(|bin| !bin.is_empty());
    bins
}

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
    let algorithm = Algorithm::BestFitDecreasing;
    let indices = order(lengths, algorithm);
    let tight = collect_bins(lengths, &indices, capacity, algorithm);
    let mut n = tight.len().div_ceil(multiple).saturating_mul(multiple);
    loop {
        let bins = spread(lengths, &indices, n);
        if bins.iter().all(|b| {
            b.len() == 1 || b.iter().map(|&i| lengths[i] as u128).sum::<u128>() <= capacity as u128
        }) {
            return Some(bins);
        }
        if n == tight.len() || n >= lengths.len() {
            return Some(tight);
        }
        n = n.saturating_add(multiple);
    }
}
