# Stochastic Processes study guide

An independent companion to Sheldon M. Ross. Start with the [chapter index](CHAPTERS.md), then use the [runnable examples](examples.md) to check a finite model.

## Edition scope

This guide follows Wiley's second edition, ISBN 9780471120629 (U.S. print cataloging: 1996). Wiley's online storefront lists different dates by region, so use the ISBN to identify the edition. The 1983 first edition's complete section order could not be verified. This is a labeled second-edition companion, not a reconstruction of the first edition or of Ross's separate *Introduction to Probability Models*. See [references and coverage](REFERENCES.md).

## How to study

Start by writing down the state, what is observable now, and which transitions assume independence. A Markov model is about sufficient state; a regenerative model instead asks when the future starts afresh. Study renewal and Markov chains side by side, then use stopping and coupling to analyze full paths rather than snapshots.

## Regenerative lab

Two independent duration draws define a cycle with a productive interval and a nonproductive interval. The regenerative clock resets only when the whole cycle ends. The lab compares the distribution of productive ticks computed at cycle boundaries with an independent tick-by-tick oracle. It keeps the truncated cycle at the horizon instead of dropping its reward. See [commands and assumptions](examples/README.md).

![Regenerative reward timeline](diagrams/renewal.svg)

## Local reader

From the repository root run `python3 -m http.server 8000` and open `http://localhost:8000`. It loads the Markdown files over HTTP and uses external scripts for rendering and code highlighting. The Markdown is also readable directly without the site.

Original explanations, examples, and drawings; no affiliation with Wiley or the author. See [LICENSE](LICENSE).
