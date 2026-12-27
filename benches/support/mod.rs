use seqpack::Bins;
use std::cmp::Reverse;

#[derive(Clone, Copy)]
pub enum Shape {
    Uniform,
    LongTail,
    Bimodal,
}

impl Shape {
    pub fn name(self) -> &'static str {
        match self {
            Self::Uniform => "uniform",
            Self::LongTail => "long-tail",
            Self::Bimodal => "bimodal",
        }
    }

    // Repeatable inputs with identical prefixes across the size sweep.
    pub fn lengths(self, count: usize, cap: usize) -> Vec<usize> {
        let mut state = 42_u64;
        let mut draw = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as usize
        };
        (0..count)
            .map(|_| match self {
                Self::Uniform => 1 + draw() % cap,
                Self::LongTail => {
                    let scale = draw().trailing_zeros().min(6);
                    1 + draw() % ((cap / 64) << scale)
                }
                Self::Bimodal => {
                    let start = if draw() % 2 == 0 { 0 } else { cap * 7 / 8 };
                    start + 1 + draw() % (cap / 8)
                }
            })
            .collect()
    }
}

// Independent scan baselines include the same ordering and output allocation
// as the public policies. All generated lengths are positive and fit the cap.
fn descending(lengths: &[usize]) -> Vec<usize> {
    let mut order: Vec<_> = (0..lengths.len()).collect();
    order.sort_by_key(|&i| Reverse(lengths[i]));
    order
}

pub fn scan_ff(lengths: &[usize], cap: usize) -> Bins {
    scan(lengths, cap, 0..lengths.len(), false)
}

pub fn scan_ffd(lengths: &[usize], cap: usize) -> Bins {
    scan(lengths, cap, descending(lengths), false)
}

pub fn scan_bf(lengths: &[usize], cap: usize) -> Bins {
    scan(lengths, cap, 0..lengths.len(), true)
}

pub fn scan_bfd(lengths: &[usize], cap: usize) -> Bins {
    scan(lengths, cap, descending(lengths), true)
}

fn scan(
    lengths: &[usize],
    cap: usize,
    indices: impl IntoIterator<Item = usize>,
    best: bool,
) -> Bins {
    let mut bins = Bins::new();
    let mut remaining = Vec::new();
    for i in indices {
        let mut fits = (0..bins.len()).filter(|&j| remaining[j] >= lengths[i]);
        let target = if best {
            fits.min_by_key(|&j| remaining[j])
        } else {
            fits.next()
        };
        let id = target.unwrap_or_else(|| {
            bins.push(Vec::new());
            remaining.push(cap);
            bins.len() - 1
        });
        remaining[id] -= lengths[i];
        bins[id].push(i);
    }
    bins
}

pub fn scan_lpt(lengths: &[usize], count: usize) -> Bins {
    let order = descending(lengths);
    let mut bins = vec![vec![]; count];
    let mut loads = vec![0usize; count];
    for i in order {
        let id = (0..count).min_by_key(|&j| loads[j]).unwrap();
        loads[id] += lengths[i];
        bins[id].push(i);
    }
    bins
}
