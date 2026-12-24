//! Percentiles, confidence intervals and verdicts. See SPEC.md section 9.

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

#[derive(Clone, Copy, Debug)]
pub struct Estimate {
    pub value: f64,
    /// The 95% confidence interval. One process alone says nothing about variation.
    pub interval: Option<(f64, f64)>,
}

/// The samples of one metric, grouped by process. Never empty, and neither is any group.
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

/// Resampling few processes understates how much they vary. This is the usual correction: the
/// t distribution instead of the normal one, and n - 1 instead of n.
fn widening(processes: usize) -> f64 {
    const T: [f64; 20] = [
        12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160, 2.145, 2.131,
        2.120, 2.110, 2.101, 2.093, 2.086,
    ];
    let n = processes as f64;
    let t = T.get(processes - 2).copied().unwrap_or(1.96 + 2.4 / (n - 1.0));
    t / 1.96 * (n / (n - 1.0)).sqrt()
}

fn interval(value: f64, mut resamples: Vec<f64>, processes: usize) -> Option<(f64, f64)> {
    if processes < 2 {
        return None;
    }
    resamples.sort_by(f64::total_cmp);
    let widen = |bound: f64| value + (bound - value) * widening(processes);
    Some((widen(percentile(&resamples, 2.5)), widen(percentile(&resamples, 97.5))))
}

pub fn estimate(groups: &Groups, p: f64) -> Estimate {
    let value = pooled(groups.iter(), p);
    let interval = interval(value, resampled(groups, p, &mut Rng(1)), groups.len());
    Estimate { value, interval: interval.map(|(low, high)| (low.max(0.0), high)) }
}

/// How many times larger `a` is than `b`. `None` when either contains zeros.
pub fn ratio(a: &Groups, b: &Groups, p: f64) -> Option<Estimate> {
    let mut rng = Rng(2);
    let (top, bottom) = (resampled(a, p, &mut rng), resampled(b, p, &mut rng));
    let value = (pooled(a.iter(), p) / pooled(b.iter(), p)).ln();
    // On a log scale, 2 times and half are equally far from 1.
    let logs: Vec<f64> = top.iter().zip(&bottom).map(|(a, b)| (a / b).ln()).collect();
    if !value.is_finite() || logs.iter().any(|log| !log.is_finite()) {
        return None;
    }
    let interval = interval(value, logs, a.len().min(b.len()));
    Some(Estimate { value: value.exp(), interval: interval.map(|(low, high)| (low.exp(), high.exp())) })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    FirstLower,
    SecondLower,
    Tie,
    /// Too few processes to say anything.
    Unknown,
}

/// SPEC.md section 9: a tie when the interval of the ratio includes 1, the difference is under
/// 5%, or the values differ by no more than `negligible`.
pub fn verdict(a: &Groups, b: &Groups, p: f64, negligible: f64) -> Verdict {
    let (left, right) = (pooled(a.iter(), p), pooled(b.iter(), p));
    let lower = if left < right { Verdict::FirstLower } else { Verdict::SecondLower };
    if (left - right).abs() <= negligible {
        return Verdict::Tie;
    }
    match ratio(a, b, p) {
        // Zeros on one side only: no ratio, but clearly different.
        None => lower,
        Some(Estimate { interval: None, .. }) => Verdict::Unknown,
        Some(Estimate { value, interval: Some((low, high)) }) => {
            if (low <= 1.0 && high >= 1.0) || (0.95..=1.05).contains(&value) { Verdict::Tie } else { lower }
        }
    }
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

    /// Processes of 20 samples around `centre`, each process with its own offset.
    fn noisy(centre: f64, processes: usize, seed: u64) -> Groups {
        let mut rng = Rng(seed);
        let mut noise = move |size: f64| (rng.below(2001) as f64 / 1000.0 - 1.0) * size;
        (0..processes)
            .map(|_| {
                let offset = noise(0.1);
                (0..20).map(|_| centre * (1.0 + offset + noise(0.1))).collect()
            })
            .collect()
    }

    #[test]
    fn finds_real_differences() {
        for processes in [5, 10] {
            let (a, b) = (noisy(20.0, processes, 1), noisy(10.0, processes, 2));
            assert_eq!(verdict(&a, &b, 50.0, 0.0), Verdict::SecondLower);
            assert_eq!(verdict(&b, &a, 50.0, 0.0), Verdict::FirstLower);
        }
    }

    /// Equal entries: the 95% interval should miss 1 in about 5% of the cases, for any number of processes.
    #[test]
    fn intervals_are_wide_enough_with_few_processes() {
        for processes in [3, 5, 10] {
            let misses = (0..200).filter(|&i| {
                let (a, b) = (noisy(10.0, processes, 1000 + i), noisy(10.0, processes, 9000 + i));
                let (low, high) = ratio(&a, &b, 50.0).unwrap().interval.unwrap();
                low > 1.0 || high < 1.0
            });
            let misses = misses.count();
            assert!(misses <= 18, "{processes} processes: {misses} of 200");
        }
    }

    #[test]
    fn zeros_and_single_processes() {
        let (zero, some) = (vec![vec![0.0]; 5], vec![vec![50.0]; 5]);
        assert_eq!(verdict(&zero, &zero, 50.0, 0.0), Verdict::Tie);
        assert_eq!(verdict(&zero, &some, 50.0, 0.0), Verdict::FirstLower);
        assert_eq!(verdict(&some, &zero, 50.0, 0.0), Verdict::SecondLower);
        assert_eq!(verdict(&some, &zero, 50.0, 60.0), Verdict::Tie);
        assert_eq!(verdict(&vec![vec![1.0]], &vec![vec![9.0]], 50.0, 0.0), Verdict::Unknown);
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
