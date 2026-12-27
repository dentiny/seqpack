# seqpack

Group variable-length sequences into token-limited batches. Pass lengths and get
back lists of original indices. The crate has no dependencies.

## Usage

```rust
use seqpack::{Algorithm, bin_count, pack, pack_with};

let lengths = [4, 3, 2, 1];
let balanced = pack(&lengths, 5, 2).unwrap();
let bins = pack_with(&lengths, 5, Algorithm::FirstFitDecreasing);
assert_eq!(balanced, bins);
assert_eq!(bin_count(&lengths, 5, Algorithm::FirstFitDecreasing), 2);
```

## Choosing a strategy

| Rust API | Placement |
| --- | --- |
| `Algorithm::FirstFit` | First feasible bin in input order |
| `Algorithm::FirstFitDecreasing` | First feasible bin after sorting longest first |
| `Algorithm::BestFitDecreasing` | Tightest feasible bin after sorting longest first |

Use `pack_with` for placement or `bin_count` to count bins without collecting
their contents. Use `pack` for balanced placement with a target multiple.
A zero multiple returns `None`.

Balanced follows [Rollkit's packing policy](https://github.com/Adcock-AGI-Inc/rollkit/blob/66f439d58429c6118445b8d5b74cc152e6ba5338/trainkit/packing/binpack.py#L12-L67).
It rounds the BFD count up to a multiple, then places each sequence in the
lightest bin. If that exceeds capacity, it falls back to BFD when the initial
count was already aligned. Otherwise it tries successively larger multiples.
Empty bins are omitted, so divisibility is not guaranteed for sparse inputs.

Equal lengths preserve input order. Ties favor the earliest bin. Oversized
items stay in singleton bins. Lengths and capacity are nonnegative integers.
Zero-length items fit even in full bins.

First fit uses a max segment tree and best fit uses an ordered set of
(remaining capacity, bin index) pairs. Each strategy takes O(n log n) time
and O(n) space before balancing. Each balancing attempt adds O(n log(n+1))
time using a min-heap.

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
Use `pack` when both balancing and capacity checks are required.
