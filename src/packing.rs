use std::cmp::Reverse;

/// Each bin contains indices into the original input.
pub type Bins = Vec<Vec<usize>>;

pub(crate) fn descending(lengths: &[usize]) -> Vec<usize> {
    let mut indices: Vec<_> = (0..lengths.len()).collect();
    indices.sort_by_key(|&i| Reverse(lengths[i]));
    indices
}
