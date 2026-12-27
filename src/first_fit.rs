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

// Leaves follow bin creation order. None excludes unused and oversized
// bins, whereas Some(0) still accepts a zero-length sequence.
struct SegmentTree {
    base: usize,
    room: Vec<Option<usize>>,
}

impl SegmentTree {
    fn new(n: usize) -> Self {
        let base = n.next_power_of_two();
        Self {
            base,
            room: vec![None; 2 * base],
        }
    }

    fn find(&self, size: usize) -> Option<(usize, usize)> {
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
