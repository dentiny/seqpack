use crate::{BalancingPolicy, Bins, packing::descending};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Longest processing time first, using sequence length as the cost.
/// Ties go to the earliest bin.
#[derive(Debug, Clone, Copy, Default)]
pub struct LongestProcessingTime;

impl BalancingPolicy for LongestProcessingTime {
    fn balance(&self, lengths: &[usize], bin_count: usize) -> Option<Bins> {
        if bin_count == 0 {
            return None;
        }
        Some(self.spread(lengths, &descending(lengths), bin_count))
    }
}

impl LongestProcessingTime {
    // The combined packer reuses the order computed for BFD across retries.
    pub(crate) fn spread(&self, lengths: &[usize], indices: &[usize], n: usize) -> Bins {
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
}
