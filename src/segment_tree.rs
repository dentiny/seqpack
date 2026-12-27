// Leaves follow bin creation order. None excludes unused, closed and oversized
// bins, whereas Some(0) still accepts a zero-length sequence.
pub(crate) struct SegmentTree {
    base: usize,
    room: Vec<Option<usize>>,
}

impl SegmentTree {
    pub(crate) fn new(n: usize) -> Self {
        let base = n.next_power_of_two();
        Self {
            base,
            room: vec![None; 2 * base],
        }
    }

    pub(crate) fn find(&self, size: usize) -> Option<(usize, usize)> {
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

    pub(crate) fn update(&mut self, id: usize, remaining: Option<usize>) {
        let mut node = self.base + id;
        self.room[node] = remaining;
        while node > 1 {
            node /= 2;
            self.room[node] = self.room[node * 2].max(self.room[node * 2 + 1]);
        }
    }
}
