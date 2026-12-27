use crate::{BalancingPolicy, Bins};
use std::collections::BinaryHeap;

/// Multiway Karmarkar–Karp differencing for balancing token loads.
///
/// Repeatedly merge the two partitions with the largest load spreads,
/// pairing the heaviest bin of one with the lightest of the other.
/// This heuristic targets load balance without enforcing a capacity limit.
/// Results are ordered by descending load, then descending item count, then
/// descending first index. Call [`BalancingPolicy::balance`] directly when
/// equal counts are mandatory, as [`crate::Packer`] can fall back to its
/// initial capacity-constrained placement.
///
/// ```
/// use seqpack::{BalancingPolicy, KarmarkarKarp};
///
/// let policy = KarmarkarKarp { equal_size: true };
/// let lengths = [8, 7, 6, 5, 4, 3];
/// let bins = policy.balance(&lengths, 3).unwrap();
/// assert!(bins.iter().all(|bin| bin.len() == 2));
/// assert!(bins.iter().all(|bin| bin.iter().map(|&i| lengths[i]).sum::<usize>() == 11));
/// assert_eq!(policy.balance(&lengths, 4), None);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct KarmarkarKarp {
    /// Require equal item counts. Return `None` if the count is not divisible
    /// by the number of bins. Defaults to unrestricted counts.
    pub equal_size: bool,
}

// Live bins are disjoint, so the first index breaks any remaining ties after
// load and cardinality. A shared next-index array lets us join bins in O(1).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Bin {
    load: u128,
    count: usize,
    head: usize,
    tail: usize,
}

// Heap order is largest spread, then heaviest bin. Omit empty trailing bins
// so the initial heap takes linear space even for many partitions.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Partition {
    spread: u128,
    bins: Vec<Bin>,
}

impl Partition {
    fn new(mut bins: Vec<Bin>, k: usize) -> Self {
        bins.sort_unstable_by(|a, b| b.cmp(a));
        let lightest = if bins.len() == k { bins[k - 1].load } else { 0 };
        Self {
            spread: bins[0].load - lightest,
            bins,
        }
    }

    /// Pair bin i with bin k-1-i. Bins paired with an implicit empty bin
    /// survive unchanged. Only the two overlapping tails need to be joined.
    fn merge(self, other: Self, k: usize, next: &mut [Option<usize>]) -> Self {
        let mut left = self.bins;
        let mut right = other.bins;
        let overlap = (left.len() + right.len()).saturating_sub(k);
        let split = left.len() - overlap;
        for bin in &mut left[split..] {
            let partner = right.pop().unwrap();
            next[bin.tail] = Some(partner.head);
            bin.tail = partner.tail;
            bin.count += partner.count;
            bin.load += partner.load;
        }
        left.append(&mut right);
        Self::new(left, k)
    }
}

impl BalancingPolicy for KarmarkarKarp {
    fn balance(&self, lengths: &[usize], bin_count: usize) -> Option<Bins> {
        if bin_count == 0 || (self.equal_size && !lengths.len().is_multiple_of(bin_count)) {
            return None;
        }
        if lengths.is_empty() {
            return Some(Vec::new());
        }

        let k = bin_count.min(lengths.len());
        let mut order: Vec<_> = (0..lengths.len()).collect();
        order.sort_unstable_by_key(|&i| (lengths[i], i));
        let seed = |indices: &[usize]| {
            let bins = indices
                .iter()
                .map(|&i| Bin {
                    load: lengths[i] as u128,
                    count: 1,
                    head: i,
                    tail: i,
                })
                .collect();
            Partition::new(bins, k)
        };

        // Equal-size seeds contribute one item per bin on every merge.
        // With unrestricted counts the k largest singletons merge first:
        // until all k bins are occupied, their spread stays at the maximum.
        let (rest, largest) = order.split_at(order.len() - k);
        let width = if self.equal_size { k } else { 1 };
        let mut heap: BinaryHeap<_> = rest.chunks(width).map(seed).collect();
        heap.push(seed(largest));
        let mut next = vec![None; lengths.len()];
        let mut current = heap.pop()?;
        while let Some(other) = heap.pop() {
            heap.push(current.merge(other, k, &mut next));
            current = heap.pop()?;
        }

        Some(
            current
                .bins
                .into_iter()
                .map(|bin| {
                    let mut indices = Vec::with_capacity(bin.count);
                    indices.extend(std::iter::successors(Some(bin.head), |&i| next[i]));
                    indices
                })
                .collect(),
        )
    }
}
