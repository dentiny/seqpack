use crate::{Bins, PackingPolicy, packing::descending};
use std::collections::BTreeSet;

/// Choose the tightest feasible bin, breaking ties by creation order.
#[derive(Debug, Clone, Copy, Default)]
pub struct BestFitDecreasing;

impl PackingPolicy for BestFitDecreasing {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins {
        collect_bins(lengths, &descending(lengths), capacity)
    }

    fn bin_count(&self, lengths: &[usize], capacity: usize) -> usize {
        place(lengths, &descending(lengths), capacity, |_, _| {})
    }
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
