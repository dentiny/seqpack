use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use seqpack::{
    BalancingPolicy, BestFit, BestFitDecreasing, Bins, FirstFit, FirstFitDecreasing, KarmarkarKarp,
    LongestProcessingTime, NextFit, NextFitDecreasing, Packer, PackingPolicy, PackingStats,
    StreamingPacker, pack,
};
use std::hint::black_box;
mod support;
use support::{Shape, scan_bf, scan_bfd, scan_ff, scan_ffd, scan_lpt};

// Generic calls keep each concrete policy eligible for inlining.
fn policy<P: PackingPolicy>(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    name: &str,
    policy: P,
    lengths: &[usize],
    cap: usize,
    scan: impl Fn(&[usize], usize) -> Bins,
) {
    group.bench_function(format!("{name}/pack"), |b| {
        b.iter(|| policy.pack(black_box(lengths), cap))
    });
    group.bench_function(format!("{name}/count"), |b| {
        b.iter(|| policy.bin_count(black_box(lengths), cap))
    });
    if lengths.len() <= 8192 {
        let expected = scan(lengths, cap);
        assert_eq!(policy.pack(lengths, cap), expected);
        assert_eq!(policy.bin_count(lengths, cap), expected.len());
        group.bench_function(format!("{name}/scan"), |b| {
            b.iter(|| scan(black_box(lengths), cap))
        });
    }
}

fn workload(c: &mut Criterion, shape: Shape, n: usize, cap: usize) {
    let data = shape.lengths(n, cap);
    let lengths = data.as_slice();
    let count = BestFitDecreasing.bin_count(lengths, cap);
    let mut group = c.benchmark_group(format!("{}/{n}/{cap}", shape.name()));
    group.throughput(Throughput::Elements(n as u64));

    for slots in [4, 32] {
        group.bench_function(format!("stream/{slots}"), |b| {
            b.iter(|| {
                let mut stream = StreamingPacker::new(cap, slots).unwrap();
                for &length in black_box(lengths) {
                    if let Some(bin) = stream.push(length) {
                        black_box(bin);
                    }
                }
                for bin in stream.finish() {
                    black_box(bin);
                }
            })
        });
    }

    group.bench_function("limited/nfd-4", |b| {
        b.iter(|| {
            NextFitDecreasing
                .pack_with_limit(black_box(lengths), cap, 4)
                .unwrap()
        })
    });
    group.bench_function("limited/bfd-4", |b| {
        b.iter(|| {
            BestFitDecreasing
                .pack_with_limit(black_box(lengths), cap, 4)
                .unwrap()
        })
    });

    group.bench_function("nf/pack", |b| {
        b.iter(|| NextFit.pack(black_box(lengths), cap))
    });
    group.bench_function("nf/count", |b| {
        b.iter(|| NextFit.bin_count(black_box(lengths), cap))
    });

    group.bench_function("nfd/pack", |b| {
        b.iter(|| NextFitDecreasing.pack(black_box(lengths), cap))
    });
    group.bench_function("nfd/count", |b| {
        b.iter(|| NextFitDecreasing.bin_count(black_box(lengths), cap))
    });

    policy(&mut group, "ff", FirstFit, lengths, cap, scan_ff);
    policy(
        &mut group,
        "ffd",
        FirstFitDecreasing,
        lengths,
        cap,
        scan_ffd,
    );
    policy(&mut group, "bf", BestFit, lengths, cap, scan_bf);
    policy(&mut group, "bfd", BestFitDecreasing, lengths, cap, scan_bfd);

    group.bench_function("lpt/balance", |b| {
        b.iter(|| {
            LongestProcessingTime
                .balance(black_box(lengths), count)
                .unwrap()
        })
    });
    if n <= 8192 {
        assert_eq!(
            LongestProcessingTime.balance(lengths, count).unwrap(),
            scan_lpt(lengths, count)
        );
        group.bench_function("lpt/scan", |b| {
            b.iter(|| scan_lpt(black_box(lengths), count))
        });
    }

    // Use a fixed rank count for comparable balancing workloads. Every
    // benchmark size is divisible by eight, including the equal-size case.
    group.bench_function("ranks-8/lpt", |b| {
        b.iter(|| {
            LongestProcessingTime
                .balance(black_box(lengths), 8)
                .unwrap()
        })
    });
    for (name, equal_size) in [("kk", false), ("kk-equal", true)] {
        let policy = KarmarkarKarp { equal_size };
        group.bench_function(format!("ranks-8/{name}"), |b| {
            b.iter(|| policy.balance(black_box(lengths), 8).unwrap())
        });
    }

    let packer = Packer::new(BestFitDecreasing)
        .with_capacity(cap)
        .with_multiple(8);
    let bins = pack(lengths, cap, 8).unwrap();
    assert_eq!(packer.pack(lengths).unwrap(), bins);
    group.bench_function("stats/from-bins", |b| {
        b.iter(|| PackingStats::from_bins(black_box(lengths), black_box(&bins), cap).unwrap())
    });
    group.bench_function("balanced/shared-sort", |b| {
        b.iter(|| pack(black_box(lengths), cap, 8))
    });
    group.bench_function("balanced/composed", |b| {
        b.iter(|| packer.pack(black_box(lengths)))
    });
    group.finish();
}

fn benchmarks(c: &mut Criterion) {
    for n in [128, 512, 2048, 8192, 32768] {
        workload(c, Shape::Uniform, n, 8192);
    }
    for cap in [4096, 32768, 131072] {
        workload(c, Shape::Uniform, 2048, cap);
    }
    for shape in [Shape::LongTail, Shape::Bimodal] {
        workload(c, shape, 2048, 8192);
    }
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);
