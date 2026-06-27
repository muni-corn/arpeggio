//! Weighted k-means clustering in Oklab, including the Calculate trait impl.
//!
//! `kmeans_colors` provides the k-means algorithm generically via the
//! `Calculate` trait. This module extends it with an `OklabSample` newtype
//! wrapping `palette::Oklab` so we can implement the foreign `Calculate`
//! trait without triggering the orphan rule.
//!
//! The distance metric is squared Euclidean in Oklab — equivalent to
//! ΔE² in Oklab space, which is a good proxy for perceptual color difference.

use kmeans_colors::{Calculate, Kmeans, get_kmeans};
use palette::{IntoColor, Oklab, Oklch};
use rand::Rng;

/// Newtype wrapping `Oklab` so we can implement the foreign `Calculate` trait.
///
/// Transparent and copy — no overhead over using `Oklab` directly.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct OklabSample(pub Oklab);

impl OklabSample {
    fn new(l: f32, a: f32, b: f32) -> Self {
        Self(Oklab::new(l, a, b))
    }
}

impl Calculate for OklabSample {
    #[allow(clippy::cast_possible_truncation)]
    fn get_closest_centroid(buf: &[Self], centroids: &[Self], indices: &mut Vec<u8>) {
        for color in buf {
            let mut best_index = 0_usize;
            let mut best_diff = f32::MAX;
            for (idx, cent) in centroids.iter().enumerate() {
                let diff = Self::difference(color, cent);
                if diff < best_diff {
                    best_diff = diff;
                    best_index = idx;
                }
            }
            indices.push(best_index as u8);
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn recalculate_centroids(
        mut rng: &mut impl Rng,
        buf: &[Self],
        centroids: &mut [Self],
        indices: &[u8],
    ) {
        for (idx, cent) in centroids.iter_mut().enumerate() {
            let mut sl = 0f32;
            let mut sa = 0f32;
            let mut sb = 0f32;
            let mut count: u64 = 0;
            for (&jdx, &color) in indices.iter().zip(buf) {
                if jdx as usize == idx {
                    sl += color.0.l;
                    sa += color.0.a;
                    sb += color.0.b;
                    count += 1;
                }
            }
            if count != 0 {
                let n = count as f32;
                *cent = Self::new(sl / n, sa / n, sb / n);
            } else {
                *cent = Self::create_random(&mut rng);
            }
        }
    }

    fn check_loop(centroids: &[Self], old_centroids: &[Self]) -> f32 {
        let mut dl = 0f32;
        let mut da = 0f32;
        let mut db = 0f32;
        for (c0, c1) in centroids.iter().zip(old_centroids) {
            dl += c0.0.l - c1.0.l;
            da += c0.0.a - c1.0.a;
            db += c0.0.b - c1.0.b;
        }
        dl * dl + da * da + db * db
    }

    fn create_random(rng: &mut impl Rng) -> Self {
        // Oklab: L in [0, 1], a/b roughly in [-0.5, 0.5]
        Self::new(
            rng.random_range(0f32..=1.0),
            rng.random_range(-0.5_f32..=0.5),
            rng.random_range(-0.5_f32..=0.5),
        )
    }

    #[inline]
    fn difference(c1: &Self, c2: &Self) -> f32 {
        let dl = c1.0.l - c2.0.l;
        let da = c1.0.a - c2.0.a;
        let db = c1.0.b - c2.0.b;
        dl * dl + da * da + db * db
    }
}

/// A single dominant color cluster from the image.
#[derive(Debug, Clone)]
pub struct Cluster {
    /// The cluster centroid in Oklab.
    pub centroid: Oklab,

    /// Fraction of the total pixel population assigned to this cluster.
    /// Sums to 1.0 across all clusters.
    pub weight: f32,
}

impl Cluster {
    /// Returns the centroid converted to Oklch.
    pub fn as_oklch(&self) -> Oklch {
        self.centroid.into_color()
    }
}

/// Runs k-means clustering on Oklab pixel samples.
///
/// Performs multiple runs with different seeds and returns the run with the
/// lowest convergence score. The number of runs is fixed at 3 for a balance
/// of quality and speed.
///
/// # Arguments
/// - `samples` - Oklab pixel samples from `ingest`
/// - `k` - number of clusters
/// - `seed` - base random seed; runs use seed, seed+1, seed+2
///
/// # Returns
/// A vector of `Cluster`s sorted by descending weight (most dominant first).
pub fn run_kmeans(samples: &[Oklab], k: usize, seed: u64) -> Vec<Cluster> {
    const RUNS: u64 = 3;
    const MAX_ITER: usize = 20;
    const CONVERGE: f32 = 0.0025;

    if samples.is_empty() {
        return Vec::new();
    }

    // clamp k to the number of distinct samples to avoid degenerate cases
    let k = k.min(samples.len());

    // wrap samples in newtype
    let wrapped: Vec<OklabSample> = samples.iter().map(|&s| OklabSample(s)).collect();

    let mut best: Kmeans<OklabSample> = Kmeans::new();
    for run in 0..RUNS {
        let result = get_kmeans(k, MAX_ITER, CONVERGE, false, &wrapped, seed + run);
        if result.score < best.score {
            best = result;
        }
    }

    // count how many pixels landed in each centroid
    let total = samples.len() as f32;
    let mut counts = vec![0_u32; k];
    for &idx in &best.indices {
        let i = idx as usize;
        if i < k {
            counts[i] += 1;
        }
    }

    // build clusters, discarding empty centroids
    let mut clusters: Vec<Cluster> = best
        .centroids
        .into_iter()
        .zip(counts)
        .filter(|(_, count)| *count > 0)
        .map(|(sample, count)| Cluster {
            centroid: sample.0,
            weight: count as f32 / total,
        })
        .collect();

    // sort by descending weight so callers get the most dominant colors first
    clusters.sort_unstable_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap());

    clusters
}
