use std::collections::BTreeMap;

/// Online best fit with a bounded number of open bins.
///
/// Each push assigns the next zero-based input index. Bins are returned in
/// completion order. Consume every result from [`Self::push`] and call
/// [`Self::finish`] at the end to retrieve the remaining bins.
///
/// ```
/// use seqpack::StreamingPacker;
///
/// let mut stream = StreamingPacker::new(10, 2).unwrap();
/// assert_eq!(stream.push(6), None);
/// assert_eq!(stream.push(7), None);
/// assert_eq!(stream.push(3), Some(vec![1, 2]));
/// assert_eq!(stream.finish().collect::<Vec<_>>(), vec![vec![0]]);
/// ```
#[derive(Debug, Clone)]
pub struct StreamingPacker {
    capacity: usize,
    max_open_bins: usize,
    max_sequences_per_bin: usize,
    min_residual_tokens: usize,
    next_index: usize,
    // The first index uniquely identifies a bin and orders ties by creation.
    open: BTreeMap<(usize, usize), Vec<usize>>,
}

impl StreamingPacker {
    /// Close bins as soon as they fill. Return `None` for zero open slots.
    /// Use [`Self::with_limits`] to bound memory for streams of zero-length items.
    pub fn new(capacity: usize, max_open_bins: usize) -> Option<Self> {
        Self::with_limits(capacity, max_open_bins, usize::MAX, 0)
    }

    /// Close a bin when its item count reaches `max_sequences_per_bin` or
    /// its remaining token capacity is at most `min_residual_tokens`.
    /// Zero open slots or a zero sequence limit return `None`.
    pub fn with_limits(
        capacity: usize,
        max_open_bins: usize,
        max_sequences_per_bin: usize,
        min_residual_tokens: usize,
    ) -> Option<Self> {
        if max_open_bins == 0 || max_sequences_per_bin == 0 {
            return None;
        }
        Some(Self {
            capacity,
            max_open_bins,
            max_sequences_per_bin,
            min_residual_tokens,
            next_index: 0,
            open: BTreeMap::new(),
        })
    }

    /// Number of unfinished bins currently buffered.
    pub fn open_bins(&self) -> usize {
        self.open.len()
    }

    /// Add one length to the tightest feasible bin, preferring older bins.
    /// If a new bin needs a slot, emit the fullest open bin first. A sequence
    /// that immediately closes its own bin never displaces an open bin.
    ///
    /// # Panics
    /// Panics if the number of inputs exceeds `usize::MAX`.
    #[must_use = "consume the emitted bin before pushing the next sequence"]
    pub fn push(&mut self, length: usize) -> Option<Vec<usize>> {
        let index = self.next_index;
        self.next_index = index.checked_add(1).expect("stream index exhausted");

        let fit = self.open.range((length, 0)..).next().map(|(&key, _)| key);
        if let Some(key @ (room, first)) = fit {
            let mut bin = self.open.remove(&key).unwrap();
            bin.push(index);
            let left = room - length;
            if left <= self.min_residual_tokens || bin.len() == self.max_sequences_per_bin {
                return Some(bin);
            }
            self.open.insert((left, first), bin);
            return None;
        }

        let left = self.capacity.saturating_sub(length);
        if left <= self.min_residual_tokens || self.max_sequences_per_bin == 1 {
            return Some(vec![index]);
        }
        let evicted = if self.open.len() == self.max_open_bins {
            self.flush()
        } else {
            None
        };
        self.open.insert((left, index), vec![index]);
        evicted
    }

    /// Emit the fullest pending bin, breaking ties by creation order.
    /// Subsequent pushes continue the same input index sequence.
    pub fn flush(&mut self) -> Option<Vec<usize>> {
        self.open.pop_first().map(|(_, bin)| bin)
    }

    /// Consume the stream and emit pending bins in [`Self::flush`] order.
    pub fn finish(self) -> impl Iterator<Item = Vec<usize>> {
        self.open.into_values()
    }
}
