use crate::segment_tree::SegmentTree;
use crate::{Bins, PackingPolicy};

/// Place each sequence in the earliest feasible bin, in input order.
#[derive(Debug, Clone, Copy, Default)]
pub struct FirstFit;

impl PackingPolicy for FirstFit {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins {
        collect(lengths, capacity, 0..lengths.len())
    }

    fn bin_count(&self, lengths: &[usize], capacity: usize) -> usize {
        place(lengths, capacity, 0..lengths.len(), |_, _| {})
    }
}

pub(crate) fn collect(
    lengths: &[usize],
    capacity: usize,
    indices: impl IntoIterator<Item = usize>,
) -> Bins {
    let mut bins = Bins::new();
    place(lengths, capacity, indices, |id, i| {
        if id == bins.len() {
            bins.push(Vec::new());
        }
        bins[id].push(i);
    });
    bins
}

pub(crate) fn place(
    lengths: &[usize],
    capacity: usize,
    indices: impl IntoIterator<Item = usize>,
    mut emit: impl FnMut(usize, usize),
) -> usize {
    let mut tree = SegmentTree::new(lengths.len());
    let mut count = 0;
    for i in indices {
        let size = lengths[i];
        let (room, id) = tree.find(size).unwrap_or_else(|| {
            count += 1;
            (capacity, count - 1)
        });
        if let Some(left) = room.checked_sub(size) {
            tree.update(id, left);
        }
        emit(id, i);
    }
    count
}
