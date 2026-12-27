import random
import unittest

import seqpack


def reference(lengths, cap, algorithm, multiple=1):
    order = list(range(len(lengths)))
    if algorithm != "ff":
        order.sort(key=lambda i: -lengths[i])
    bins, loads = [], []
    for i in order:
        fits = [j for j, load in enumerate(loads) if load + lengths[i] <= cap]
        if not fits:
            j = len(bins)
            bins.append([])
            loads.append(0)
        elif algorithm in ("ff", "ffd"):
            j = fits[0]
        else:
            j = max(fits, key=loads.__getitem__)
        loads[j] += lengths[i]
        bins[j].append(i)

    if algorithm != "balanced":
        return bins
    n = (len(bins) + multiple - 1) // multiple * multiple
    while True:
        spread = [[] for _ in range(n)]
        loads = [0] * n
        for i in order:
            j = min(range(n), key=loads.__getitem__)
            spread[j].append(i)
            loads[j] += lengths[i]
        if all(load <= cap or len(b) == 1 for b, load in zip(spread, loads)):
            return [b for b in spread if b]
        if n == len(bins):
            return bins
        n += multiple


class PackingTest(unittest.TestCase):
    def test_differential(self):
        rng = random.Random(42)
        for _ in range(1000):
            cap = rng.randrange(0, 65)
            lengths = [rng.randrange(cap + 3) for _ in range(rng.randrange(65))]
            for rule in ("ff", "ffd", "bfd"):
                expected = reference(lengths, cap, rule)
                self.assertEqual(seqpack.pack(lengths, cap, algorithm=rule), expected)
                self.assertEqual(seqpack.bin_count(lengths, cap, algorithm=rule), len(expected))
            for multiple in (1, 2, 8):
                self.assertEqual(seqpack.pack(lengths, cap, multiple=multiple),
                                 reference(lengths, cap, "balanced", multiple))

    def test_errors(self):
        for kwargs in (dict(multiple=0), dict(algorithm="bad"), dict(algorithm="ff", multiple=2)):
            with self.assertRaises(ValueError):
                seqpack.pack([1], 2, **kwargs)
        with self.assertRaises(OverflowError):
            seqpack.pack([-1], 2)
