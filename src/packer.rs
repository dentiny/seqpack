use crate::{BalancingPolicy, Bins, LongestProcessingTime, PackingPolicy, balance::rebalance};

/// Combine a capacity-constrained packing policy with a load balancer.
///
/// The packing policy supplies the initial bin count and the fallback placement.
/// The balancer receives the original lengths and the rounded target count.
/// For plain placement without balancing, call [`PackingPolicy::pack`] directly.
///
/// ```
/// use seqpack::{FirstFit, LongestProcessingTime, Packer};
///
/// let packer = Packer::new(FirstFit)
///     .with_balancer(LongestProcessingTime)
///     .with_capacity(10)
///     .with_multiple(2);
/// assert_eq!(packer.pack(&[4, 3, 6, 7]), Some(vec![vec![3], vec![2], vec![0], vec![1]]));
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Packer<P, B = LongestProcessingTime> {
    policy: P,
    balancer: B,
    capacity: Option<usize>,
    multiple: usize,
    max_sequences: usize,
}

impl<P: PackingPolicy> Packer<P> {
    /// Start with longest processing time first and a target multiple of one.
    /// Set the capacity with [`Self::with_capacity`] before packing.
    pub fn new(policy: P) -> Self {
        Self {
            policy,
            balancer: LongestProcessingTime,
            capacity: None,
            multiple: 1,
            max_sequences: usize::MAX,
        }
    }
}

impl<P: PackingPolicy, B: BalancingPolicy> Packer<P, B> {
    /// Replace the balancer while preserving the policy and limits.
    pub fn with_balancer<T: BalancingPolicy>(self, balancer: T) -> Packer<P, T> {
        Packer {
            policy: self.policy,
            balancer,
            capacity: self.capacity,
            multiple: self.multiple,
            max_sequences: self.max_sequences,
        }
    }

    /// Set the token capacity per bin. Oversized sequences remain singletons.
    pub fn with_capacity(mut self, capacity: usize) -> Self {
        self.capacity = Some(capacity);
        self
    }

    /// Cap the number of sequences in each bin, including zero-length items.
    /// If balancing exceeds this limit, return the original limited placement
    /// even if its bin count is not a multiple of the requested target.
    /// Defaults to unlimited. A zero limit makes [`Self::pack`] return `None`.
    pub fn with_max_sequences_per_bin(mut self, limit: usize) -> Self {
        self.max_sequences = limit;
        self
    }

    /// Round the target bin count up to this multiple. Empty bins are omitted.
    pub fn with_multiple(mut self, multiple: usize) -> Self {
        self.multiple = multiple;
        self
    }

    /// Return original indices grouped into bins. Returns `None` for an unset
    /// capacity, a zero multiple or sequence limit, or a target rejected by the balancer.
    pub fn pack(&self, lengths: &[usize]) -> Option<Bins> {
        let capacity = self.capacity?;
        if self.multiple == 0 || self.max_sequences == 0 {
            return None;
        }
        let initial = if self.max_sequences >= lengths.len() {
            self.policy.pack(lengths, capacity)
        } else {
            self.policy
                .pack_with_limit(lengths, capacity, self.max_sequences)?
        };
        rebalance(
            lengths,
            capacity,
            self.multiple,
            self.max_sequences,
            initial,
            |n| self.balancer.balance(lengths, n),
        )
    }
}
