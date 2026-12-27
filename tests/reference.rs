use seqpack::{
    BestFit, BestFitDecreasing, Bins, FirstFit, FirstFitDecreasing, NextFit, NextFitDecreasing,
    Packer, PackingPolicy, pack,
};
use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Scan {
    CurrentBin,
    CurrentBinDecreasing,
    Arrival,
    LongestFirst,
    TightestArrival,
    TightestLongestFirst,
}

// Linear scans keep this independent of the tree and heap implementations.
fn reference(
    lengths: &[usize],
    cap: usize,
    rule: Scan,
    limit: usize,
    multiple: Option<usize>,
) -> Bins {
    let mut order: Vec<_> = (0..lengths.len()).collect();
    if matches!(
        rule,
        Scan::CurrentBinDecreasing | Scan::LongestFirst | Scan::TightestLongestFirst
    ) {
        order.sort_by_key(|&i| Reverse(lengths[i]));
    }
    let mut bins = Bins::new();
    let mut loads = Vec::new();
    for &i in &order {
        let fits = |&j: &usize| bins[j].len() < limit && loads[j] + lengths[i] <= cap;
        let fit = match rule {
            Scan::CurrentBin | Scan::CurrentBinDecreasing => {
                loads.len().checked_sub(1).filter(fits)
            }
            Scan::TightestArrival | Scan::TightestLongestFirst => {
                (0..bins.len()).filter(fits).min_by_key(|&j| cap - loads[j])
            }
            _ => (0..bins.len()).find(fits),
        };
        let j = fit.unwrap_or_else(|| {
            bins.push(Vec::new());
            loads.push(0usize);
            bins.len() - 1
        });
        bins[j].push(i);
        loads[j] += lengths[i];
    }

    let Some(step) = multiple else { return bins };
    let mut n = bins.len().next_multiple_of(step);
    loop {
        let mut spread = vec![Vec::new(); n];
        let mut loads = vec![0; n];
        for &i in &order {
            let j = (0..n).min_by_key(|&j| loads[j]).unwrap();
            spread[j].push(i);
            loads[j] += lengths[i];
        }
        if spread
            .iter()
            .zip(loads)
            .all(|(b, load)| b.len() == 1 || load <= cap)
        {
            spread.retain(|b| !b.is_empty());
            return spread;
        }
        if n == bins.len() {
            return bins;
        }
        n += step;
    }
}

#[test]
fn compare_small_inputs_with_linear_scans() {
    let cases: [(&dyn PackingPolicy, Scan); 6] = [
        (&NextFit, Scan::CurrentBin),
        (&NextFitDecreasing, Scan::CurrentBinDecreasing),
        (&FirstFit, Scan::Arrival),
        (&FirstFitDecreasing, Scan::LongestFirst),
        (&BestFit, Scan::TightestArrival),
        (&BestFitDecreasing, Scan::TightestLongestFirst),
    ];
    // Enumerate every five-item input with lengths 0 through 4.
    for mut code in 0..5usize.pow(5) {
        let lengths = [(); 5].map(|_| {
            let size = code % 5;
            code /= 5;
            size
        });
        for cap in [0, 3, 6] {
            for (policy, rule) in cases {
                let expected = reference(&lengths, cap, rule, usize::MAX, None);
                assert_eq!(policy.pack(&lengths, cap), expected);
                assert_eq!(policy.bin_count(&lengths, cap), expected.len());
                for limit in [1, 2, 3, 5] {
                    let expected = reference(&lengths, cap, rule, limit, None);
                    assert_eq!(
                        policy.pack_with_limit(&lengths, cap, limit),
                        Some(expected),
                        "{rule:?}, lengths={lengths:?}, capacity={cap}, limit={limit}"
                    );
                }
            }
            for multiple in [1, 2, 8] {
                let expected = reference(
                    &lengths,
                    cap,
                    Scan::TightestLongestFirst,
                    usize::MAX,
                    Some(multiple),
                );
                let composed = Packer::new(BestFitDecreasing)
                    .with_capacity(cap)
                    .with_multiple(multiple);
                assert_eq!(composed.pack(&lengths), Some(expected.clone()));
                assert_eq!(pack(&lengths, cap, multiple), Some(expected));
            }
        }
    }
}
