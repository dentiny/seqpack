use seqpack::{Bins, StreamingPacker};

#[test]
fn best_fit_ties_and_evictions_use_creation_order() {
    let mut stream = StreamingPacker::new(10, 2).unwrap();
    assert_eq!(stream.push(6), None);
    assert_eq!(stream.push(7), None);
    assert_eq!(stream.push(2), None);
    assert_eq!(stream.push(8), Some(vec![1, 2]));
    assert_eq!(stream.push(2), Some(vec![3, 4]));
    assert_eq!(stream.push(6), None);
    assert_eq!(stream.push(4), Some(vec![0, 6]));
    assert_eq!(stream.push(6), None);
    assert_eq!(stream.push(9), Some(vec![5]));
    assert_eq!(stream.finish().collect::<Bins>(), vec![vec![8], vec![7]]);
}

#[test]
fn immediate_outputs_do_not_displace_buffered_items() {
    let mut stream = StreamingPacker::with_limits(10, 1, 3, 1).unwrap();
    assert_eq!(stream.push(5), None);
    assert_eq!(stream.push(usize::MAX), Some(vec![1]));
    assert_eq!(stream.push(9), Some(vec![2]));
    assert_eq!(stream.push(0), None);
    assert_eq!(stream.push(0), Some(vec![0, 3, 4]));
    assert_eq!(stream.push(6), None);
    assert_eq!(stream.push(3), Some(vec![5, 6]));
    assert_eq!(stream.flush(), None);
}

#[test]
fn flush_and_resume_from_a_snapshot() {
    let mut stream = StreamingPacker::new(10, 2).unwrap();
    assert_eq!(stream.flush(), None);
    assert_eq!(stream.push(4), None);
    assert_eq!(stream.push(8), None);
    let checkpoint = stream.clone();
    assert_eq!(stream.flush(), Some(vec![1]));
    assert_eq!(stream.push(6), Some(vec![0, 2]));
    assert_eq!(stream.finish().count(), 0);
    assert_eq!(
        checkpoint.finish().collect::<Bins>(),
        vec![vec![1], vec![0]]
    );
}

#[test]
fn boundary_settings() {
    assert!(StreamingPacker::new(1, 0).is_none());
    assert!(StreamingPacker::with_limits(1, 1, 0, 0).is_none());
    for mut stream in [
        StreamingPacker::new(0, 1).unwrap(),
        StreamingPacker::with_limits(10, 2, 1, 0).unwrap(),
        StreamingPacker::with_limits(10, 2, 3, 10).unwrap(),
    ] {
        for (i, length) in [0, 1, usize::MAX].into_iter().enumerate() {
            assert_eq!(stream.push(length), Some(vec![i]));
        }
        assert_eq!(stream.open_bins(), 0);
    }
}

// Independent small-input model. Keep bins in creation order and recompute
// loads from their indices instead of maintaining a remaining-capacity index.
fn reference(lengths: &[usize], slots: usize, limit: usize, threshold: usize) -> Bins {
    let mut open = Bins::new();
    let mut output = Bins::new();
    let load = |bin: &Vec<usize>| bin.iter().map(|&i| lengths[i]).sum::<usize>();
    for (i, &length) in lengths.iter().enumerate() {
        let fit = (0..open.len())
            .filter(|&j| load(&open[j]) + length <= 3)
            .min_by_key(|&j| 3 - load(&open[j]));
        let id = fit.unwrap_or_else(|| {
            open.push(vec![]);
            open.len() - 1
        });
        open[id].push(i);
        if load(&open[id]) + threshold >= 3 || open[id].len() == limit {
            output.push(open.remove(id));
        } else if open.len() > slots {
            let fullest = (0..slots).min_by_key(|&j| 3 - load(&open[j])).unwrap();
            output.push(open.remove(fullest));
        }
    }
    open.sort_by_key(|bin| 3 - load(bin));
    output.extend(open);
    output
}

#[test]
fn match_linear_reference_and_preserve_every_index() {
    for mut code in 0..5usize.pow(5) {
        let lengths = [(); 5].map(|_| {
            let size = code % 5;
            code /= 5;
            size
        });
        for slots in [1, 2, 4] {
            for limit in [2, 5] {
                for threshold in [0, 1] {
                    let mut stream =
                        StreamingPacker::with_limits(3, slots, limit, threshold).unwrap();
                    let mut output = Bins::new();
                    for length in lengths {
                        output.extend(stream.push(length));
                        assert!(stream.open_bins() <= slots);
                    }
                    output.extend(stream.finish());
                    assert_eq!(output, reference(&lengths, slots, limit, threshold));
                    let mut ids = output.concat();
                    ids.sort_unstable();
                    assert_eq!(ids, [0, 1, 2, 3, 4]);
                }
            }
        }
    }
}
