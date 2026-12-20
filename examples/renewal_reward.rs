//! Exact up-time histogram for independent alternating renewal cycles.
//! Durations are drawn uniformly from labels (1,a) and (1,b). Counts
//! use denominator 4^h: unused draws are padded rather than discarded.
fn weight(exp: usize) -> u64 {
    1_u64 << (2 * exp)
}

fn histogram(a: usize, b: usize, h: usize) -> Vec<u64> {
    assert!((1..=4).contains(&a) && (1..=4).contains(&b) && h <= 12);
    let mut layers = vec![vec![1]];
    for t in 1..=h {
        let mut counts = vec![0; t + 1];
        for u in [1, a] {
            for d in [1, b] {
                if u + d >= t {
                    counts[u.min(t)] += weight(t - 1);
                } else {
                    for (k, n) in layers[t - u - d].iter().enumerate() {
                        counts[u + k] += n * weight(u + d - 1);
                    }
                }
            }
        }
        layers.push(counts);
    }
    layers.pop().unwrap()
}

/// Oracle: tick-level enumeration; no cycle-length jumps or DP layers.
struct Oracle {
    a: usize,
    b: usize,
    h: usize,
    counts: Vec<u64>,
}

impl Oracle {
    fn walk(&mut self, t: usize, up: usize, down: usize, draws: usize, reward: usize) {
        if t == self.h {
            self.counts[reward] += weight(self.h - draws);
        } else if up != 0 {
            self.walk(t + 1, up - 1, down, draws, reward + 1);
        } else if down != 0 {
            self.walk(t + 1, 0, down - 1, draws, reward);
        } else {
            for u in [1, self.a] {
                for d in [1, self.b] {
                    self.walk(t, u, d, draws + 1, reward);
                }
            }
        }
    }
}

fn main() {
    let mut comparisons = 0;
    for a in 1..=4 {
        for b in 1..=4 {
            for h in 0..=12 {
                let got = histogram(a, b, h);
                let mut oracle = Oracle { a, b, h, counts: vec![0; h + 1] };
                oracle.walk(0, 0, 0, 0, 0);
                assert_eq!(got, oracle.counts);
                assert_eq!(got.iter().sum::<u64>(), weight(h));
                comparisons += 1;
            }
        }
    }
    let fixture = histogram(2, 3, 4);
    assert_eq!(fixture, vec![0, 64, 96, 96, 0]);
    println!("cases={comparisons}; a=2 b=3 h=4 counts={fixture:?}; denominator=256");
}
