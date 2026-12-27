use crate::{FirstFit, FirstFitDecreasing, PackingPolicy};
use std::cmp::Reverse;
use std::collections::BTreeSet;

/// Each bin contains indices into the original input.
pub type Bins = Vec<Vec<usize>>;

/// Placement rule for capacity-constrained packing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    FirstFit,
    FirstFitDecreasing,
    BestFitDecreasing,
}

pub(crate) fn descending(lengths: &[usize]) -> Vec<usize> {
    let mut indices: Vec<_> = (0..lengths.len()).collect();
    indices.sort_by_key(|&i| Reverse(lengths[i]));
    indices
}

// The count-only path shares all placement decisions but skips output allocation.
fn place(
    lengths: &[usize],
    indices: &[usize],
    capacity: usize,
    mut emit: impl FnMut(usize, usize),
) -> usize {
    let mut available = BTreeSet::<(usize, usize)>::new();
    let mut count = 0;
    for &i in indices {
        let size = lengths[i];
        let fit = available.range((size, 0)..).next().copied();
        let (room, id) = fit.unwrap_or_else(|| {
            count += 1;
            (capacity, count - 1)
        });
        if let Some(left) = room.checked_sub(size) {
            available.remove(&(room, id));
            available.insert((left, id));
        }
        emit(id, i);
    }
    count
}

pub(crate) fn collect_bins(lengths: &[usize], indices: &[usize], capacity: usize) -> Bins {
    let mut bins = Bins::new();
    place(lengths, indices, capacity, |id, i| {
        if id == bins.len() {
            bins.push(Vec::new());
        }
        bins[id].push(i);
    });
    bins
}

/// Pack without rebalancing. Oversized items occupy singleton bins.
pub fn pack_with(lengths: &[usize], capacity: usize, algorithm: Algorithm) -> Bins {
    match algorithm {
        Algorithm::FirstFit => FirstFit.pack(lengths, capacity),
        Algorithm::FirstFitDecreasing => FirstFitDecreasing.pack(lengths, capacity),
        Algorithm::BestFitDecreasing => collect_bins(lengths, &descending(lengths), capacity),
    }
}

/// Return the exact number of bins for pack_with without building the output.
pub fn bin_count(lengths: &[usize], capacity: usize, algorithm: Algorithm) -> usize {
    match algorithm {
        Algorithm::FirstFit => FirstFit.bin_count(lengths, capacity),
        Algorithm::FirstFitDecreasing => FirstFitDecreasing.bin_count(lengths, capacity),
        Algorithm::BestFitDecreasing => place(lengths, &descending(lengths), capacity, |_, _| {}),
    }
}
