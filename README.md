# seqpack

Group variable-length sequences into token-limited batches. Pass lengths and get
back lists of original indices. The Rust core has no required dependencies.
The optional Python extension releases the GIL during placement.

## Python

From this checkout, run `python -m pip install .` with Python 3.10+ and stable Rust.

```python
import seqpack

lengths = [3, 3, 2, 2, 2]
assert seqpack.pack(lengths, 6, multiple=2) == [[0, 1], [2, 3, 4]]
assert seqpack.pack(lengths, 6, algorithm="ffd") == [[0, 1], [2, 3, 4]]
assert seqpack.bin_count(lengths, 6, algorithm="ffd") == 2
```

## Rust

```rust
use seqpack::{Algorithm, bin_count, pack, pack_with};

let lengths = [4, 3, 2, 1];
let balanced = pack(&lengths, 5, 2).unwrap();
let bins = pack_with(&lengths, 5, Algorithm::FirstFitDecreasing);
assert_eq!(balanced, bins);
assert_eq!(bin_count(&lengths, 5, Algorithm::FirstFitDecreasing), 2);
```

## Choosing a strategy

| Python | Rust | Placement |
| --- | --- | --- |
| `ff` | `FirstFit` | First feasible bin in input order |
| `ffd` | `FirstFitDecreasing` | First feasible bin after sorting longest first |
| `bfd` | `BestFitDecreasing` | Tightest feasible bin after sorting longest first |
| `balanced` | `pack` | BFD followed by longest-first load balancing |

Python `pack` defaults to balanced with `multiple=1`. Only balanced accepts
a different multiple. A zero multiple returns `None` in Rust and raises
`ValueError` in Python. The count-only API supports the three unbalanced
strategies and defaults to BFD in Python.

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
python -m pip install .
python -m unittest discover -s tests
```
