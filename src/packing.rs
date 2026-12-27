use crate::{FirstFit, PackingPolicy, first_fit};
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

pub(crate) fn order(lengths: &[usize], algorithm: Algorithm) -> Vec<usize> {
    let mut indices: Vec<_> = (0..lengths.len()).collect();
    if algorithm != Algorithm::FirstFit {
        indices.sort_by_key(|&i| Reverse(lengths[i]));
    }
    indices
}

// The count-only path shares all placement decisions but skips output allocation.
fn place(
    lengths: &[usize],
    indices: &[usize],
    capacity: usize,
    algorithm: Algorithm,
    mut emit: impl FnMut(usize, usize),
) -> usize {
    if algorithm != Algorithm::BestFitDecreasing {
        return first_fit::place(lengths, capacity, indices.iter().copied(), emit);
    }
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

pub(crate) fn collect_bins(
    lengths: &[usize],
    indices: &[usize],
    capacity: usize,
    algorithm: Algorithm,
) -> Bins {
    let mut bins = Bins::new();
    place(lengths, indices, capacity, algorithm, |id, i| {
        if id == bins.len() {
            bins.push(Vec::new());
        }
        bins[id].push(i);
    });
    bins
}

/// Pack without rebalancing. Oversized items occupy singleton bins.
pub fn pack_with(lengths: &[usize], capacity: usize, algorithm: Algorithm) -> Bins {
    if algorithm == Algorithm::FirstFit {
        return FirstFit.pack(lengths, capacity);
    }
    collect_bins(lengths, &order(lengths, algorithm), capacity, algorithm)
}

/// Return the exact number of bins for pack_with without building the output.
pub fn bin_count(lengths: &[usize], capacity: usize, algorithm: Algorithm) -> usize {
    if algorithm == Algorithm::FirstFit {
        return FirstFit.bin_count(lengths, capacity);
    }
    place(
        lengths,
        &order(lengths, algorithm),
        capacity,
        algorithm,
        |_, _| {},
    )
}
