use seqpack::{Algorithm, Algorithm::*, Bins, bin_count, pack, pack_with};
use std::cmp::Reverse;

// Linear scans keep this independent of the tree and heap implementations.
fn reference(lengths: &[usize], cap: usize, rule: Algorithm, multiple: Option<usize>) -> Bins {
    let mut order: Vec<_> = (0..lengths.len()).collect();
    if rule != FirstFit {
        order.sort_by_key(|&i| Reverse(lengths[i]));
    }
    let mut bins = Bins::new();
    let mut loads = Vec::new();
    for &i in &order {
        let mut fits = (0..bins.len()).filter(|&j| loads[j] + lengths[i] <= cap);
        let fit = match rule {
            BestFitDecreasing => fits.min_by_key(|&j| cap - loads[j]),
            _ => fits.next(),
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
    // Enumerate every five-item input with lengths 0 through 4.
    for mut code in 0..5usize.pow(5) {
        let lengths = [(); 5].map(|_| {
            let size = code % 5;
            code /= 5;
            size
        });
        for cap in [0, 3, 6] {
            for rule in [FirstFit, FirstFitDecreasing, BestFitDecreasing] {
                let expected = reference(&lengths, cap, rule, None);
                assert_eq!(pack_with(&lengths, cap, rule), expected);
                assert_eq!(bin_count(&lengths, cap, rule), expected.len());
            }
            for multiple in [1, 2, 8] {
                let expected = reference(&lengths, cap, BestFitDecreasing, Some(multiple));
                assert_eq!(pack(&lengths, cap, multiple), Some(expected));
            }
        }
    }
}
