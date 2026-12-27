use crate::{Bins, PackingPolicy};
use std::ops::Range;

/// Pack contiguous runs of sequences in input order. Once a sequence
/// starts a new bin, earlier bins stay closed.
///
/// Runs in linear time with constant auxiliary space beyond the output.
///
/// ```
/// use seqpack::{NextFit, PackingPolicy};
///
/// // The last 4 would fit in the first bin, but that bin is closed.
/// let lengths = [6, 7, 4];
/// assert_eq!(NextFit.pack(&lengths, 10), vec![vec![0], vec![1], vec![2]]);
/// assert_eq!(NextFit.bin_count(&lengths, 10), 3);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct NextFit;

impl PackingPolicy for NextFit {
    fn pack(&self, lengths: &[usize], capacity: usize) -> Bins {
        runs(lengths, capacity, usize::MAX, |size| size)
            .map(Iterator::collect)
            .collect()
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
        Some(
            runs(lengths, capacity, max_sequences, |size| size)
                .map(Iterator::collect)
                .collect(),
        )
    }

    fn bin_count(&self, lengths: &[usize], capacity: usize) -> usize {
        runs(lengths, capacity, usize::MAX, |size| size).count()
    }
}

/// Yield ranges into the input slice, which holds either lengths or sorted
/// indices. Always consume the first item so
/// oversized sequences form singletons, even when followed by a zero.
pub(crate) fn runs(
    items: &[usize],
    capacity: usize,
    max_sequences: usize,
    length_of: impl Fn(usize) -> usize,
) -> impl Iterator<Item = Range<usize>> {
    let mut end = 0;
    std::iter::from_fn(move || {
        let start = end;
        let first = length_of(*items.get(start)?);
        end += 1;
        if let Some(mut room) = capacity.checked_sub(first) {
            let stop = start.saturating_add(max_sequences).min(items.len());
            for &item in &items[end..stop] {
                let size = length_of(item);
                if size > room {
                    break;
                }
                room -= size;
                end += 1;
            }
        }
        Some(start..end)
    })
}
