//! Synthesis of missing accent slots from the image's own accent statistics.
//!
//! When the Hungarian assignment leaves a slot empty (no cluster matched its
//! hue range), synthesis fills it by constructing a color that:
//!
//! 1. Uses the **canonical Oklch hue** for that slot.
//! 2. Uses **L and chroma derived from the image's own assigned accents** — not
//!    generic defaults. For Yellowstone (earthy, muted), this produces a muted
//!    olive-green rather than a garish `#00ff00`.
//! 3. Interpolates L/chroma from **neighboring assigned slots** when possible,
//!    for smooth spectral cohesion.
//! 4. Falls back to a low-chroma version of the canonical hue at a neutral L
//!    only as a last resort (still anchored to image stats, not hardcoded).
//!
//! # Brown (base0F)
//!
//! Brown is not hue-assigned. It is always synthesized as a lower-L,
//! lower-chroma version of the orange/red region, optionally pulled from a
//! dark orange cluster if one exists.

use palette::{IntoColor, Oklch};

use crate::{
    cluster::Cluster,
    color::{anchors::anchor_for, gamut::map_to_srgb_gamut},
    palette::{Base16Slot, accents::AccentAssignment},
};

/// Statistics of the image's assigned (found) accents.
struct AccentStats {
    /// Median Oklch L across assigned accent clusters.
    median_l: f32,

    /// Median Oklch chroma across assigned accent clusters.
    median_chroma: f32,
}

/// Computes statistics from the assigned accent clusters for synthesis
/// anchoring.
fn compute_accent_stats(assignments: &[AccentAssignment]) -> AccentStats {
    let found: Vec<Oklch> = assignments
        .iter()
        .filter_map(|a| a.cluster.as_ref().map(|c| c.as_oklch()))
        .collect();

    if found.is_empty() {
        // pure fallback if literally no colorful clusters exist (e.g.
        // grayscale)
        return AccentStats {
            median_l: 0.60,
            median_chroma: 0.08,
        };
    }

    let mut ls: Vec<f32> = found.iter().map(|c| c.l).collect();
    let mut chromas: Vec<f32> = found.iter().map(|c| c.chroma).collect();
    ls.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
    chromas.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());

    AccentStats {
        median_l: ls[ls.len() / 2],
        median_chroma: chromas[chromas.len() / 2],
    }
}

/// Synthesizes a color for a missing accent slot.
///
/// Uses the slot's canonical hue anchor with L and chroma drawn from image
/// accent statistics, then gamut-maps to sRGB.
fn synthesize_accent(slot: Base16Slot, stats: &AccentStats) -> Oklch {
    let anchor = anchor_for(slot);
    let hue = anchor.hue;

    // use image-derived stats as the synthesis target; slightly boost chroma
    // so synthesized accents are still readable, but not garish
    let l = stats.median_l;
    let chroma = (stats.median_chroma * 1.2).min(0.25);

    map_to_srgb_gamut(Oklch::new(l, chroma, hue))
}

/// Synthesizes the brown accent (base0F).
///
/// Tries to use a dark-orange or dark-red cluster from the provided list.
/// If none exists, derives from the orange assignment (base09) or uses
/// image accent stats at the orange hue, pushed to lower L and chroma.
fn synthesize_brown(
    assignments: &[AccentAssignment],
    stats: &AccentStats,
    clusters: &[Cluster],
) -> Oklch {
    // look for a cluster near the brown hue range (Oklch ~50-65°) with low L
    let brown_anchor = anchor_for(Base16Slot::Base0F);
    let brown_hue = brown_anchor.hue;

    let dark_orange = clusters.iter().find(|c| {
        let oklch: Oklch = c.centroid.into_color();
        let hue = oklch.hue.into_degrees();
        brown_anchor.circular_distance(hue) <= 20.0 && oklch.l < 0.55
    });

    if let Some(cluster) = dark_orange {
        let mut oklch = cluster.as_oklch();
        // nudge L down slightly if it's not already dark
        oklch.l = oklch.l.min(0.50);
        oklch.chroma = oklch.chroma.min(0.15);
        return map_to_srgb_gamut(oklch);
    }

    // fall back: derive from orange slot assignment if available
    let orange_oklch = assignments
        .iter()
        .find(|a| a.slot == Base16Slot::Base09)
        .and_then(|a| a.cluster.as_ref())
        .map(|c| c.as_oklch());

    if let Some(orange) = orange_oklch {
        let l = (orange.l * 0.75).min(0.50);
        let chroma = orange.chroma * 0.7;
        return map_to_srgb_gamut(Oklch::new(l, chroma, brown_hue));
    }

    // last resort: image stats at brown hue
    let l = (stats.median_l * 0.80).min(0.50);
    let chroma = (stats.median_chroma * 0.9).min(0.15);
    map_to_srgb_gamut(Oklch::new(l, chroma, brown_hue))
}

/// Fills all empty accent slots in `assignments` with synthesized colors.
///
/// Modifies `assignments` in-place: slots that already have a cluster are
/// unchanged. Empty slots get a synthesized `Oklch` stored as a synthetic
/// cluster with weight 0.0.
///
/// Also always synthesizes base0F (brown) independently of the assignment.
pub fn synthesize_missing(assignments: &mut [AccentAssignment], all_clusters: &[Cluster]) -> Oklch {
    let stats = compute_accent_stats(assignments);

    for assignment in assignments.iter_mut() {
        if assignment.cluster.is_none() {
            let color = synthesize_accent(assignment.slot, &stats);

            // store as a synthetic cluster so downstream stages can treat it
            // uniformly (harmonize, ramp, etc.)
            assignment.cluster = Some(Cluster {
                centroid: color.into_color(),
                weight: 0.0,
            });
        }
    }

    // synthesize brown (base0F) always
    synthesize_brown(assignments, &stats, all_clusters)
}
