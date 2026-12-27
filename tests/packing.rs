use seqpack::{Algorithm::*, bin_count, pack, pack_with};

#[test]
fn stable_placement() {
    let lengths = [7, 6, 4, 2];
    assert_eq!(
        pack_with(&lengths, 10, FirstFit),
        vec![vec![0, 3], vec![1, 2]]
    );
    let lengths = [6, 5, 3, 2];
    assert_eq!(
        pack_with(&lengths, 8, BestFitDecreasing),
        vec![vec![0, 3], vec![1, 2]]
    );
    assert_eq!(
        pack_with(&[4, 4, 2, 2], 6, FirstFitDecreasing),
        vec![vec![0, 2], vec![1, 3]]
    );
}

#[test]
fn boundaries() {
    for rule in [FirstFit, FirstFitDecreasing, BestFitDecreasing] {
        assert_eq!(bin_count(&[], 0, rule), 0);
        assert_eq!(pack_with(&[9, 0, 0], 0, rule), vec![vec![0], vec![1, 2]]);
        assert_eq!(bin_count(&[usize::MAX, 1], usize::MAX, rule), 2);
    }
    assert_eq!(pack(&[], 0, 0), None);
    assert_eq!(pack(&[1, 1], 2, usize::MAX), Some(vec![vec![0], vec![1]]));
    assert_eq!(
        pack(&[usize::MAX, usize::MAX, 1], usize::MAX, 1)
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn tight_fit_falls_back_to_bfd() {
    // LPT produces 7 and 5, while BFD fits both bins exactly.
    assert_eq!(
        pack(&[3, 3, 2, 2, 2], 6, 2).unwrap(),
        vec![vec![0, 1], vec![2, 3, 4]]
    );
}
