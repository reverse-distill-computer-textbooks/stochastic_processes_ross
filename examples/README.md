# Alternating renewal reward

From the repository root:

```sh
python3 examples/renewal_reward.py
rustc --edition=2021 -D warnings examples/renewal_reward.rs -o /tmp/renewal-reward
/tmp/renewal-reward
```

A cycle starts with a productive duration of either 1 or (a) ticks, then a nonproductive duration of either 1 or (b) ticks. Each duration uses a separate fair bit; coincident outcomes are retained with multiplicity. The state starts at a regeneration boundary. Reward is measured on the half-open interval from time zero to the horizon, with one unit for each productive tick. The four equiprobable choices per cycle give a common denominator of (4^h) by padding unneeded choices, not by counting those choices as completed cycles.

The tests compare 208 cases against a tick oracle. With (a=2), (b=3), and (h=4), rewards 0 through 4 have numerators `[0,64,96,96,0]` over 256. This is a bounded integer-time example, not a simulation or a steady-state approximation.
