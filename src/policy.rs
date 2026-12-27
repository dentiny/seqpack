use crate::Bins;

/// A capacity-constrained placement strategy.
///
/// Return original indices, using each index exactly once. Built-in policies
/// keep oversized sequences in singleton bins and break ties by bin ID.
pub trait PackingPolicy {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins;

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
