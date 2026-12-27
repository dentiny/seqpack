use crate::BestFitDecreasing;
use crate::{FirstFit, FirstFitDecreasing, PackingPolicy};
use std::cmp::Reverse;

/// Each bin contains indices into the original input.
pub type Bins = Vec<Vec<usize>>;

/// Placement rule for capacity-constrained packing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    FirstFit,
    FirstFitDecreasing,
    BestFitDecreasing,
}

pub(crate) fn descending(lengths: &[usize]) -> Vec<usize> {
    let mut indices: Vec<_> = (0..lengths.len()).collect();
    indices.sort_by_key(|&i| Reverse(lengths[i]));
    indices
}

/// Pack without rebalancing. Oversized items occupy singleton bins.
pub fn pack_with(lengths: &[usize], capacity: usize, algorithm: Algorithm) -> Bins {
    match algorithm {
        Algorithm::FirstFit => FirstFit.pack(lengths, capacity),
        Algorithm::FirstFitDecreasing => FirstFitDecreasing.pack(lengths, capacity),
        Algorithm::BestFitDecreasing => BestFitDecreasing.pack(lengths, capacity),
    }
}

/// Return the exact number of bins for pack_with without building the output.
pub fn bin_count(lengths: &[usize], capacity: usize, algorithm: Algorithm) -> usize {
    match algorithm {
        Algorithm::FirstFit => FirstFit.bin_count(lengths, capacity),
        Algorithm::FirstFitDecreasing => FirstFitDecreasing.bin_count(lengths, capacity),
        Algorithm::BestFitDecreasing => BestFitDecreasing.bin_count(lengths, capacity),
    }
}
