"""Writes `positions.txt`: the exact distribution of some positions of a sample, with 60
digits. Run with: python positions.py > positions.txt

Each line has how many are picked, of how many, which one of them in order (from 1), and
ten ranges, each as its last value and its probability. The i-th pick is at most x when at
least i of the picks are among the first x + 1 numbers, which is hypergeometric.
"""
from mpmath import mp, mpf

mp.dps = 60


def at_most(x, i, amount, total):
    """The probability that the i-th pick is at most x."""
    first = x + 1
    if total - first < amount - i + 1:  # Too few are left after x for the rest.
        lowest = amount - (total - first)
        if lowest >= i:
            return mpf(1)
    # Adds the probabilities that j picks are among the first ones, for j < i.
    low = max(0, amount - (total - first))
    term = mpf(1)
    if low == 0:
        for k in range(amount):
            term *= mpf(total - first - k) / (total - k)
    else:
        for k in range(total - first):
            term *= mpf(amount - k) / (total - k)
        # All the numbers after x are picked: C(amount, m) / C(total, m), m = total - first.
    result = mpf(0)
    for j in range(low, i):
        result += term
        if j >= first:
            break
        term *= mpf(first - j) * (amount - j) / ((j + 1) * mpf(total - first - amount + j + 1))
    return 1 - result


for amount, total, places in [
    (1, 2**64 - 1, [1]),
    (2, 3 * 2**62, [1, 2]),
    (3, 1000, [1, 2, 3]),
    (10, 10**9, [1, 5, 10]),
    (300, 10**6, [1, 150, 300]),
    (500, 1007, [1, 250, 499]),
    (900, 1007, [100, 450, 800]),
]:
    for i in places:
        edges, before = [], mpf(0)
        for tenth in range(1, 11):
            low, high = 0, total - 1
            while low < high:
                middle = (low + high) // 2
                if at_most(middle, i, amount, total) >= mpf(tenth) / 10 - mpf(10) ** -40:
                    high = middle
                else:
                    low = middle + 1
            value = at_most(low, i, amount, total) if tenth < 10 else mpf(1)
            if tenth == 10:
                low = total - 1
            if value > before:
                edges.append(f"{low}:{mp.nstr(value - before, 15)}")
            before = value
        print(amount, total, i, *edges)
