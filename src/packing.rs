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

// Leaves follow bin creation order. None excludes unused and oversized
// bins, whereas Some(0) still accepts a zero-length sequence.
struct FirstFit {
    base: usize,
    room: Vec<Option<usize>>,
}

impl FirstFit {
    fn new(n: usize) -> Self {
        let base = n.next_power_of_two();
        Self {
            base,
            room: vec![None; 2 * base],
        }
    }

    fn take(&self, size: usize) -> Option<(usize, usize)> {
        if self.room[1]? < size {
            return None;
        }
        let mut node = 1;
        while node < self.base {
            node *= 2;
            if self.room[node] < Some(size) {
                node += 1;
            }
        }
        Some((self.room[node]?, node - self.base))
    }

    fn update(&mut self, id: usize, remaining: usize) {
        let mut node = self.base + id;
        self.room[node] = Some(remaining);
        while node > 1 {
            node /= 2;
            self.room[node] = self.room[node * 2].max(self.room[node * 2 + 1]);
        }
    }
}

// The count-only path shares all placement decisions but skips output allocation.
fn place(
    lengths: &[usize],
    indices: &[usize],
    capacity: usize,
    algorithm: Algorithm,
    mut emit: impl FnMut(usize, usize),
) -> usize {
    let mut tree =
        (algorithm != Algorithm::BestFitDecreasing).then(|| FirstFit::new(indices.len()));
    let mut available = BTreeSet::<(usize, usize)>::new();
    let mut count = 0;
    for &i in indices {
        let size = lengths[i];
        let fit = match &tree {
            Some(tree) => tree.take(size),
            None => available.range((size, 0)..).next().copied(),
        };
        let (room, id) = fit.unwrap_or_else(|| {
            count += 1;
            (capacity, count - 1)
        });
        if let Some(left) = room.checked_sub(size) {
            if let Some(tree) = &mut tree {
                tree.update(id, left);
            } else {
                available.remove(&(room, id));
                available.insert((left, id));
            }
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
    collect_bins(lengths, &order(lengths, algorithm), capacity, algorithm)
}

/// Return the exact number of bins for pack_with without building the output.
pub fn bin_count(lengths: &[usize], capacity: usize, algorithm: Algorithm) -> usize {
    place(
        lengths,
        &order(lengths, algorithm),
        capacity,
        algorithm,
        |_, _| {},
    )
}
