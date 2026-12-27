/// Token and load statistics for an existing set of bins.
///
/// Counts reflect the supplied bins, including empty bins and repeated indices.
/// Padding estimates unused slots at a fixed capacity. A training backend may
/// use a different padding policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackingStats {
    /// Number of supplied bins.
    pub bin_count: usize,
    /// Number of sequence assignments across all bins.
    pub sequence_count: usize,
    /// Sum of all assigned lengths, including overflow.
    pub total_tokens: u128,
    /// Unused slots summed separately for each bin.
    pub padding_tokens: u128,
    /// Tokens beyond capacity summed separately for each bin.
    pub overflow_tokens: u128,
    /// Smallest actual bin load, or zero for no bins.
    pub min_load: u128,
    /// Largest actual bin load, or zero for no bins.
    pub max_load: u128,
}

impl PackingStats {
    /// Inspect original sequence indices without repacking or allocating.
    /// Returns `None` if an index is outside `lengths`.
    ///
    /// ```
    /// use seqpack::{FirstFit, PackingPolicy, PackingStats};
    ///
    /// let lengths = [6, 7, 4];
    /// let bins = FirstFit.pack(&lengths, 10);
    /// let stats = PackingStats::from_bins(&lengths, &bins, 10).unwrap();
    /// assert_eq!(stats.padding_tokens, 3);
    /// assert_eq!(stats.utilization(), Some(0.85));
    /// assert_eq!(stats.load_spread(), 3);
    /// ```
    pub fn from_bins(lengths: &[usize], bins: &[Vec<usize>], capacity: usize) -> Option<Self> {
        let capacity = capacity as u128;
        let mut stats = Self {
            bin_count: bins.len(),
            sequence_count: 0,
            total_tokens: 0,
            padding_tokens: 0,
            overflow_tokens: 0,
            min_load: if bins.is_empty() { 0 } else { u128::MAX },
            max_load: 0,
        };
        for bin in bins {
            let mut load = 0u128;
            for &index in bin {
                load += *lengths.get(index)? as u128;
            }
            stats.sequence_count += bin.len();
            stats.total_tokens += load;
            stats.padding_tokens += capacity.saturating_sub(load);
            stats.overflow_tokens += load.saturating_sub(capacity);
            stats.min_load = stats.min_load.min(load);
            stats.max_load = stats.max_load.max(load);
        }
        Some(stats)
    }

    /// Fraction of fixed-capacity slots occupied, in [0, 1].
    /// Returns `None` when there are no bins or capacity is zero.
    pub fn utilization(&self) -> Option<f64> {
        let occupied = self.total_tokens - self.overflow_tokens;
        let slots = occupied + self.padding_tokens;
        (slots != 0).then(|| occupied as f64 / slots as f64)
    }

    /// Difference in tokens between the heaviest and lightest bins.
    pub fn load_spread(&self) -> u128 {
        self.max_load - self.min_load
    }
}
