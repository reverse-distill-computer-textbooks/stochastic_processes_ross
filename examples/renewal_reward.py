"""Exact up-time histogram in a discrete alternating renewal process.

Each fresh cycle independently selects an up duration from (1, a) and
a down duration from (1, b), with fair independent draws. Both labels
count even if their lengths coincide. Start up at tick zero. The result
at index k counts histories spending k of the first h ticks up; divide
by 4**h, which pads unused draws. This is not a steady-state estimate.
"""

def histogram(a, b, h):
    if not (1 <= a <= 4 and 1 <= b <= 4 and 0 <= h <= 12):
        raise ValueError("durations must be 1..4 and horizon 0..12")
    layers = [[1]]
    for t in range(1, h + 1):
        counts = [0] * (t + 1)
        for u in (1, a):
            for d in (1, b):
                if u + d >= t:
                    counts[min(u, t)] += 4 ** (t - 1)
                else:
                    for k, n in enumerate(layers[t - u - d]):
                        counts[u + k] += n * 4 ** (u + d - 1)
        layers.append(counts)
    return layers[h]

def oracle(a, b, h):
    """Enumerate cycle choices while simulating each tick independently."""
    counts = [0] * (h + 1)
    def walk(t, up, down, draws, reward):
        if t == h:
            counts[reward] += 4 ** (h - draws)
        elif up:
            walk(t + 1, up - 1, down, draws, reward + 1)
        elif down:
            walk(t + 1, 0, down - 1, draws, reward)
        else:
            for u in (1, a):
                for d in (1, b):
                    walk(t, u, d, draws + 1, reward)
    walk(0, 0, 0, 0, 0)
    return counts

if __name__ == "__main__":
    comparisons = 0
    for a in range(1, 5):
        for b in range(1, 5):
            for h in range(13):
                got = histogram(a, b, h)
                assert got == oracle(a, b, h)
                assert sum(got) == 4 ** h
                comparisons += 1
    fixture = histogram(2, 3, 4)
    assert fixture == [0, 64, 96, 96, 0]
    print(f"cases={comparisons}; a=2 b=3 h=4 counts={fixture}; denominator=256")
