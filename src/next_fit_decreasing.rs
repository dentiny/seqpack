use crate::{Bins, PackingPolicy, next_fit::runs, packing::descending};

/// Apply next fit in descending length order, preserving ties in input order.
/// Each bin covers a contiguous run of the sorted indices. Earlier bins stay
/// closed even if a later sequence would fit.
///
/// Both methods use O(n log n) time and O(n) space for ordering.
///
/// ```
/// use seqpack::{NextFitDecreasing, PackingPolicy};
///
/// let lengths = [3, 7, 4, 6];
/// // Sorted lengths are 7, 6, 4, 3. The last 3 cannot return to the first bin.
/// assert_eq!(NextFitDecreasing.pack(&lengths, 10), vec![vec![1], vec![3, 2], vec![0]]);
/// assert_eq!(NextFitDecreasing.bin_count(&lengths, 10), 3);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct NextFitDecreasing;

impl PackingPolicy for NextFitDecreasing {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins {
        let order = descending(lengths);
        runs(&order, capacity, usize::MAX, |i| lengths[i])
            .map(|range| order[range].to_vec())
            .collect()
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
        let order = descending(lengths);
        Some(
            runs(&order, capacity, max_sequences, |i| lengths[i])
                .map(|range| order[range].to_vec())
                .collect(),
        )
    }

    fn bin_count(&self, lengths: &[usize], capacity: usize) -> usize {
        let order = descending(lengths);
        runs(&order, capacity, usize::MAX, |i| lengths[i]).count()
    }
}
