use crate::segment_tree::SegmentTree;
use crate::{Bins, PackingPolicy};

/// Place each sequence in the earliest feasible bin, in input order.
#[derive(Debug, Clone, Copy, Default)]
pub struct FirstFit;

impl PackingPolicy for FirstFit {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins {
        collect(lengths, capacity, 0..lengths.len(), usize::MAX)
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
        Some(collect(lengths, capacity, 0..lengths.len(), max_sequences))
    }

    fn bin_count(&self, lengths: &[usize], capacity: usize) -> usize {
        place(lengths, capacity, 0..lengths.len(), |_, _| true)
    }
}

/// Run [`place`] in the order given by `indices` and collect its assignments.
///
/// Bins appear in creation order. Each bin lists the original indices into
/// `lengths` in the order the sequences were placed.
pub(crate) fn collect(
    lengths: &[usize],
    capacity: usize,
    indices: impl IntoIterator<Item = usize>,
    max_sequences: usize,
) -> Bins {
    let mut bins = Bins::new();
    place(lengths, capacity, indices, |id, i| {
        if id == bins.len() {
            bins.push(Vec::new());
        }
        bins[id].push(i);
        bins[id].len() < max_sequences
    });
    bins
}

/// Process `indices` in the supplied order and return the number of bins created.
///
/// Place each sequence in the earliest bin with enough room, opening a new bin
/// if none fits. Oversized sequences get singleton bins that stay out of the tree.
///
/// Call `emit(bin_id, sequence_index)` once per placement. Returning false
/// closes the bin even if token capacity remains.
pub(crate) fn place(
    lengths: &[usize],
    capacity: usize,
    indices: impl IntoIterator<Item = usize>,
    mut emit: impl FnMut(usize, usize) -> bool,
) -> usize {
    let mut tree = SegmentTree::new(lengths.len());
    let mut count = 0;
    for i in indices {
        let size = lengths[i];
        let (room, id) = tree.find(size).unwrap_or_else(|| {
            count += 1;
            (capacity, count - 1)
        });
        let keep_open = emit(id, i);
        if let Some(left) = room.checked_sub(size) {
            tree.update(id, keep_open.then_some(left));
        }
    }
    count
}
