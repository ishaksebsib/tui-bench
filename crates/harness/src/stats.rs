//! Percentiles and confidence intervals. See SPEC.md section 9.

use serde::{Deserialize, Serialize};

/// A small seeded generator (SplitMix64), so a run order can be repeated exactly.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// From 0 up to but not including `n`. The bias is far below what matters here.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

/// The value below which `p` percent of the samples lie, interpolated between neighbours.
pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    let position = p / 100.0 * (sorted.len() - 1) as f64;
    let (low, high) = (sorted[position.floor() as usize], sorted[position.ceil() as usize]);
    low + (high - low) * position.fract()
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Estimate {
    pub value: f64,
    /// 95% confidence interval.
    pub low: f64,
    pub high: f64,
}

/// The samples of one metric, grouped by process.
pub type Groups = Vec<Vec<f64>>;

const RESAMPLES: usize = 2000;

fn pooled<'a>(groups: impl Iterator<Item = &'a Vec<f64>>, p: f64) -> f64 {
    let mut all: Vec<f64> = groups.flatten().copied().collect();
    all.sort_by(f64::total_cmp);
    percentile(&all, p)
}

/// Percentiles of random re-draws of whole processes. Updates within a process resemble each
/// other, so treating them as independent would make the interval too narrow.
fn resampled(groups: &Groups, p: f64, rng: &mut Rng) -> Vec<f64> {
    (0..RESAMPLES)
        .map(|_| {
            let picks: Vec<usize> = groups.iter().map(|_| rng.below(groups.len())).collect();
            pooled(picks.iter().map(|&i| &groups[i]), p)
        })
        .collect()
}

fn interval(value: f64, mut resamples: Vec<f64>) -> Estimate {
    resamples.sort_by(f64::total_cmp);
    Estimate { value, low: percentile(&resamples, 2.5), high: percentile(&resamples, 97.5) }
}

pub fn estimate(groups: &Groups, p: f64) -> Estimate {
    interval(pooled(groups.iter(), p), resampled(groups, p, &mut Rng(1)))
}

/// How many times larger `a` is than `b`.
pub fn ratio(a: &Groups, b: &Groups, p: f64) -> Estimate {
    let mut rng = Rng(2);
    let (top, bottom) = (resampled(a, p, &mut rng), resampled(b, p, &mut rng));
    let value = pooled(a.iter(), p) / pooled(b.iter(), p);
    interval(value, top.iter().zip(&bottom).map(|(a, b)| a / b).collect())
}

/// SPEC.md: a tie when the interval includes 1 or the difference is under 5%.
pub fn is_tie(ratio: &Estimate) -> bool {
    !ratio.value.is_finite() || (ratio.low <= 1.0 && ratio.high >= 1.0) || (0.95..=1.05).contains(&ratio.value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_interpolate() {
        let values = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(percentile(&values, 0.0), 1.0);
        assert_eq!(percentile(&values, 50.0), 2.5);
        assert_eq!(percentile(&values, 100.0), 4.0);
        assert_eq!(percentile(&[7.0], 99.0), 7.0);
    }

    /// Ten processes of 50 samples around `centre`, each process with its own offset.
    fn noisy(centre: f64, seed: u64) -> Groups {
        let mut rng = Rng(seed);
        let mut noise = move |size: f64| (rng.below(2001) as f64 / 1000.0 - 1.0) * size;
        (0..10)
            .map(|_| {
                let offset = noise(0.1);
                (0..50).map(|_| centre * (1.0 + offset + noise(0.1))).collect()
            })
            .collect()
    }

    #[test]
    fn finds_real_differences_and_not_false_ones() {
        let different = ratio(&noisy(20.0, 1), &noisy(10.0, 2), 50.0);
        assert!((1.8..2.2).contains(&different.value) && !is_tie(&different), "{different:?}");
        let false_alarms =
            (0..100).filter(|&i| !is_tie(&ratio(&noisy(10.0, 100 + i), &noisy(10.0, 900 + i), 50.0))).count();
        assert!(false_alarms <= 12, "{false_alarms} of 100");
    }

    #[test]
    fn shuffle_is_repeatable_and_keeps_everything() {
        let shuffled = |seed| {
            let mut items: Vec<u32> = (0..50).collect();
            Rng(seed).shuffle(&mut items);
            items
        };
        assert_eq!(shuffled(3), shuffled(3));
        assert_ne!(shuffled(3), shuffled(4));
        let mut sorted = shuffled(3);
        sorted.sort();
        assert_eq!(sorted, (0..50).collect::<Vec<_>>());
    }
}
