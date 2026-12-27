# seqpack

Group variable-length sequences into token-limited batches. Pass lengths and get
back lists of original indices. The crate has no dependencies.

## Usage

```rust
use seqpack::{FirstFitDecreasing, PackingPolicy, pack};

let lengths = [4, 3, 2, 1];
let balanced = pack(&lengths, 5, 2).unwrap();
let bins = FirstFitDecreasing.pack(&lengths, 5);
assert_eq!(balanced, bins);
assert_eq!(FirstFitDecreasing.bin_count(&lengths, 5), 2);
```

## Choosing a strategy

| Rust API | Placement |
| --- | --- |
| `NextFit` | Only the current bin, preserving contiguous input order |
| `NextFitDecreasing` | Only the current bin after sorting longest first |
| `FirstFit` | First feasible bin in input order |
| `FirstFitDecreasing` | First feasible bin after sorting longest first |
| `BestFit` | Tightest feasible bin in input order |
| `BestFitDecreasing` | Tightest feasible bin after sorting longest first |

Import `PackingPolicy` to call `policy.pack(lengths, capacity)` or
`policy.bin_count(lengths, capacity)`. To select a policy at runtime, use
`&dyn PackingPolicy`. For balanced placement with a target multiple, call
`seqpack::pack(lengths, capacity, multiple)`.
A zero multiple returns `None`.

Balanced packing uses Best Fit Decreasing (BFD) to estimate the bin count.
It rounds that count up to the requested multiple, then uses Longest Processing
Time first (LPT) to assign each sequence to the lightest bin.
If a bin exceeds capacity, the algorithm falls back to BFD when the initial
count was already aligned. Otherwise it tries successively larger multiples.
Empty bins are omitted, so divisibility is not guaranteed for sparse inputs.

Equal lengths preserve input order. Ties favor the earliest bin. Oversized
items stay in singleton bins. Lengths and capacity are nonnegative integers.
Zero-length items fit even in full bins.

Next fit takes O(n) time and O(1) auxiliary space beyond the output.
For example, with capacity 10 and lengths `[6, 7, 4]`, it creates three bins.
First fit can put the last sequence back into the first bin and uses two.

Next fit decreasing stably sorts the original indices before the same linear
pass. Both placement and counting use O(n log n) time and O(n) ordering space.

First fit uses a max segment tree and best fit uses an ordered set of
(remaining capacity, bin index) pairs. These strategies take O(n log n) time
and O(n) space before balancing. Each balancing attempt adds O(n log(n+1))
time using a min-heap.

## Limiting sequences per bin

Use `pack_with_limit` to bound both token load and sequence count. Each of the
six built-in policies closes a bin when it reaches the sequence limit. Even
a zero-length sequence uses one slot. Oversized sequences remain singletons.

```rust
use seqpack::{NextFitDecreasing, Packer, PackingPolicy};

let lengths = [1, 4, 2, 3];
let bins = NextFitDecreasing.pack_with_limit(&lengths, 10, 2).unwrap();
assert_eq!(bins, vec![vec![1, 3], vec![2, 0]]);

let packer = Packer::new(NextFitDecreasing)
    .with_capacity(10)
    .with_max_sequences_per_bin(2);
let balanced = packer.pack(&lengths).unwrap();
assert!(balanced.iter().all(|bin| bin.len() <= 2));
```

The limit defaults to unlimited. An explicit zero returns `None`. Custom
packing policies inherit a default that splits each bin into consecutive
chunks. If balancing exceeds the sequence limit, the packer returns the
initial limited placement, which may miss the requested bin-count multiple.
For a limited count, use the returned bins' length. The existing
`bin_count` method measures unrestricted placement.

## Streaming best fit

Use `StreamingPacker` when lengths arrive one at a time. Each push assigns a
zero-based index and returns at most one completed bin. Process those bins as
they arrive and consume `finish()` to retrieve the rest.

```rust
use seqpack::{Bins, StreamingPacker};

let mut stream = StreamingPacker::new(10, 2).unwrap();
let mut output = Bins::new();
for length in [6, 7, 3, 4, 5] {
    if let Some(bin) = stream.push(length) {
        output.push(bin);
    }
}
output.extend(stream.finish());
assert_eq!(output, vec![vec![1, 2], vec![0, 3], vec![4]]);
```

The tightest feasible bin wins, with ties going to the oldest. When a new
bin needs a slot and all slots are occupied, the fullest open bin is emitted.
Full bins close immediately, so a later zero-length item cannot join them.
Oversized items are emitted alone. Output follows completion order and may
differ from batch best fit. Call `flush()` to emit one pending bin early
without resetting the index. Cloning captures an independent in-memory snapshot.

`StreamingPacker::with_limits(8192, 4, 16, 32)` keeps at most four open bins,
each with at most 16 sequences, and emits a bin when at most 32 tokens remain.
The open-bin and sequence limits must be positive. The two-argument constructor
sets no sequence limit and closes at zero remaining tokens. Use a finite
sequence limit to bound buffered indices even when many lengths are zero.
With K open slots, each push takes O(log(K + 1)) amortized time.

## Combining policies

`Packer` uses the chosen packing policy to determine the initial count and
fallback bins. The balancer then assigns the original sequences to the target
number of bins. The placement can change even when the count stays the same.

```rust
use seqpack::{FirstFit, LongestProcessingTime, Packer};

let packer = Packer::new(FirstFit)
    .with_balancer(LongestProcessingTime)
    .with_capacity(10)
    .with_multiple(2);

// First fit creates three bins. Rounding up to four gives each item its own bin.
assert_eq!(packer.pack(&[4, 3, 6, 7]).unwrap(), vec![vec![3], vec![2], vec![0], vec![1]]);
```

The defaults are LPT and a multiple of one. Set the capacity explicitly.
An unset capacity, a zero multiple, or a balancer returning `None` yields
`None`. Empty inputs with valid settings return an empty list. For BFD with
LPT, `seqpack::pack` shares a single sort across placement and balancing.
Independent policies may sort separately.

## Development

```sh
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## Independent policies

Use a concrete policy directly or accept any implementation of `PackingPolicy`
or `BalancingPolicy` in generic code. The built-in packing policies override
`bin_count` to skip building the output bins.

```rust
use seqpack::{BalancingPolicy, BestFitDecreasing, LongestProcessingTime, PackingPolicy};

let lengths = [8, 6, 3, 1];
let count = BestFitDecreasing.bin_count(&lengths, 10);
assert_eq!(BestFitDecreasing.pack(&lengths, 10), vec![vec![0], vec![1, 2, 3]]);
assert_eq!(LongestProcessingTime.balance(&lengths, count),
           Some(vec![vec![0, 3], vec![1, 2]]));
```

Standalone balancing targets a bin count without enforcing capacity.
Use `seqpack::pack` when both balancing and capacity checks are required.

## Multiway load balancing

`KarmarkarKarp` repeatedly combines the two partitions with the largest
difference between heaviest and lightest bins. It pairs heavy bins with light
ones to reduce the load gap. The heuristic does not guarantee an optimal split.

```rust
use seqpack::{BalancingPolicy, KarmarkarKarp};

let lengths = [8, 7, 6, 5, 4, 3];
let equal = KarmarkarKarp { equal_size: true };
let bins = equal.balance(&lengths, 3).unwrap();
assert!(bins.iter().all(|bin| bin.len() == 2));
assert!(bins.iter().all(|bin| bin.iter().map(|&i| lengths[i]).sum::<usize>() == 11));
assert_eq!(equal.balance(&lengths, 4), None);
```

`KarmarkarKarp::default()` allows different item counts. With `equal_size`,
each rank gets the same number of sequences and an indivisible count returns
`None`. Both modes reject a zero target, omit empty bins and return original
indices in deterministic merge order, with the heaviest bins first.

Use `balance` directly for a strict equal-count split. When used with
`Packer`, the capacity fallback can return the initial packing with unequal
counts. The cost of merging grows with the number of ranks.

## Packing statistics

Compute statistics in one pass over existing bins with constant extra space.
Packing policies incur no additional cost unless you request statistics.

```rust
use seqpack::{BestFit, PackingPolicy, PackingStats};

let lengths = [12, 6];
let bins = BestFit.pack(&lengths, 10);
let stats = PackingStats::from_bins(&lengths, &bins, 10).unwrap();
assert_eq!(stats.total_tokens, 18);
assert_eq!(stats.padding_tokens, 4);
assert_eq!(stats.overflow_tokens, 2);
assert_eq!(stats.utilization(), Some(0.8));
assert_eq!(stats.load_spread(), 6);
```

Each bin contributes up to its capacity to occupied slots. In this example
the bins occupy 10 and 6 slots out of 20. The first bin exceeds capacity by
two tokens and the second leaves four slots unused. Padding assumes a fixed
capacity per bin. Load spread uses actual loads, including overflow.

`from_bins` returns `None` for an out-of-range index. It counts repeated
indices each time and includes any explicit empty bins. With no bins or
zero capacity, utilization is undefined and returns `None`.

## Benchmarks

Criterion is a development dependency. Run the suite in test mode to check
all workloads once, then time a single group or the full suite.

```sh
cargo bench --locked --bench packing -- --test
cargo bench --locked --bench packing -- '^uniform/2048/8192/'
cargo bench --locked --bench packing
```

Benchmark IDs follow `distribution/sequences/capacity/strategy/operation`.
Each sweep changes one setting from the uniform 2,048-sequence, 8,192-token
workload. The input generator uses a fixed seed.

| Sweep | Values |
| --- | --- |
| Sequence count | 128, 512, 2,048, 8,192, 32,768 |
| Capacity | 4,096, 8,192, 32,768, 131,072 |
| Length distribution | Uniform, long tail (mostly short), bimodal (bottom and top eighths) |

All lengths are positive and scale with capacity. Generation and correctness
checks run outside the timed loop. Throughput is measured in sequences per
second. Timings include any sorting and output allocation performed by the API.

- Measure `stream/4` and `stream/32` including all pushes and the final drain.
- Measure `limited/nfd-4` and `limited/bfd-4` with at most four sequences per bin.
- Measure `stats/from-bins` on precomputed balanced bins.
- Compare `nf/pack` and `nf/count` for the single-pass next-fit policy.
- Compare `nfd/pack` and `nfd/count` with stable sorting included in both.
- Compare `ff`, `ffd`, `bf` and `bfd` using `pack` for full placement or `count` for
  bin counts only. Compare `pack` against `scan` for equivalent output.
- Compare `lpt/balance` against `lpt/scan` with the same precomputed BFD count.
- Compare `ranks-8/lpt`, `ranks-8/kk` and `ranks-8/kk-equal` at eight ranks.
- Compare `balanced/shared-sort` with `balanced/composed` for BFD followed by
  LPT with a target multiple of eight.

The suite checks exact results against linear scans through 8,192 sequences.
It skips quadratic baselines at 32,768 and checks both balanced APIs against
each other at every size.
