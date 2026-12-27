use crate::{Bins, PackingPolicy};
use std::collections::BTreeSet;

/// Process sequences in input order, choosing the tightest feasible bin.
/// Equal remaining capacities favor the earliest bin.
///
/// ```
/// use seqpack::{BestFit, PackingPolicy};
///
/// let lengths = [4, 7, 3, 6];
/// assert_eq!(BestFit.pack(&lengths, 10), vec![vec![0, 3], vec![1, 2]]);
/// assert_eq!(BestFit.bin_count(&lengths, 10), 2);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct BestFit;

impl PackingPolicy for BestFit {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins {
        collect_bins(lengths, 0..lengths.len(), capacity, usize::MAX)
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
        Some(collect_bins(
            lengths,
            0..lengths.len(),
            capacity,
            max_sequences,
        ))
    }

    fn bin_count(&self, lengths: &[usize], capacity: usize) -> usize {
        place(lengths, 0..lengths.len(), capacity, |_, _| true)
    }
}

/// Process the supplied order and emit each (bin ID, original index) assignment.
/// Return false from the callback to close a bin at the sequence limit.
pub(crate) fn place(
    lengths: &[usize],
    indices: impl IntoIterator<Item = usize>,
    capacity: usize,
    mut emit: impl FnMut(usize, usize) -> bool,
) -> usize {
    let mut available = BTreeSet::<(usize, usize)>::new();
    let mut count = 0;
    for i in indices {
        let size = lengths[i];
        // The first feasible pair minimizes remaining room, then bin ID.
        let fit = available.range((size, 0)..).next().copied();
        let (room, id) = fit.unwrap_or_else(|| {
            count += 1;
            (capacity, count - 1)
        });
        let keep_open = emit(id, i);
        if let Some(left) = room.checked_sub(size) {
            available.remove(&(room, id));
            if keep_open {
                available.insert((left, id));
            }
        }
    }
    count
}

/// Collect the assignments in bin creation order for either best-fit policy.
pub(crate) fn collect_bins(
    lengths: &[usize],
    indices: impl IntoIterator<Item = usize>,
    capacity: usize,
    max_sequences: usize,
) -> Bins {
    let mut bins = Bins::new();
    place(lengths, indices, capacity, |id, i| {
        if id == bins.len() {
            bins.push(Vec::new());
        }
        bins[id].push(i);
        bins[id].len() < max_sequences
    });
    bins
}
