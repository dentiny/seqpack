use crate::Bins;

/// A capacity-constrained placement strategy.
///
/// Return original indices, using each index exactly once. Built-in policies
/// keep oversized sequences in singleton bins and break ties by bin ID.
pub trait PackingPolicy {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins;

    /// Limit the number of sequences in each bin, including zero-length items.
    /// A zero limit returns `None`. Built-in policies enforce the limit during
    /// placement. The default splits each existing bin into consecutive chunks.
    ///
    /// ```
    /// use seqpack::{NextFitDecreasing, PackingPolicy};
    ///
    /// let bins = NextFitDecreasing.pack_with_limit(&[1, 4, 2, 3], 10, 2);
    /// assert_eq!(bins, Some(vec![vec![1, 3], vec![2, 0]]));
    /// ```
    fn pack_with_limit(
        &self,
        lengths: &[usize],
        capacity: usize,
        max_sequences: usize,
    ) -> Option<Bins> {
        if max_sequences == 0 {
            return None;
        }
        let mut result = Bins::new();
        for bin in self.pack(lengths, capacity) {
            if bin.len() <= max_sequences {
                result.push(bin);
            } else {
                result.extend(bin.chunks(max_sequences).map(<[usize]>::to_vec));
            }
        }
        Some(result)
    }

    /// Override this to avoid constructing the output when only its size matters.
    fn bin_count(&self, lengths: &[usize], capacity: usize) -> usize {
        self.pack(lengths, capacity).len()
    }
}

/// Distribute all indices across a target number of bins without a capacity limit.
/// Return None for zero bins. Empty bins are omitted.
pub trait BalancingPolicy {
    fn balance(&self, lengths: &[usize], bin_count: usize) -> Option<Bins>;
}
