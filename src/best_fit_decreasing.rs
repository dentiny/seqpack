use crate::{Bins, PackingPolicy, best_fit, packing::descending};

/// Process longest sequences first, choosing the tightest feasible bin.
#[derive(Debug, Clone, Copy, Default)]
pub struct BestFitDecreasing;

impl PackingPolicy for BestFitDecreasing {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins {
        best_fit::collect_bins(lengths, descending(lengths), capacity)
    }

    fn bin_count(&self, lengths: &[usize], capacity: usize) -> usize {
        best_fit::place(lengths, descending(lengths), capacity, |_, _| {})
    }
}
