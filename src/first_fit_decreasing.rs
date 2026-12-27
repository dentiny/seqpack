use crate::{Bins, PackingPolicy, first_fit, packing::descending};

/// Place longest sequences first, preserving input order for equal lengths.
#[derive(Debug, Clone, Copy, Default)]
pub struct FirstFitDecreasing;

impl PackingPolicy for FirstFitDecreasing {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins {
        first_fit::collect(lengths, capacity, descending(lengths), usize::MAX)
    }

    fn pack_with_limit(
        &self,
        lengths: &[usize],
        capacity: usize,
        max_sequences: usize,
    ) -> Option<Bins> {
        if max_sequences == 0 {
            return None;
        }
        Some(first_fit::collect(
            lengths,
            capacity,
            descending(lengths),
            max_sequences,
        ))
    }

    fn bin_count(&self, lengths: &[usize], capacity: usize) -> usize {
        first_fit::place(lengths, capacity, descending(lengths), |_, _| true)
    }
}
