//! Assignment of image clusters to base16 hue slots via Hungarian matching.
//!
//! # Algorithm
//!
//! 1. Filter clusters to those with sufficient chroma to be considered
//!    "colorful" (i.e. not neutrals/grays).
//! 2. Build a cost matrix: rows = colorful clusters, columns = the 7
//!    hue-assigned accent slots (base08..base0E). Cost = hue distance to the
//!    slot's calibrated anchor, scaled to [0, 1].
//! 3. Run the Hungarian algorithm to find the globally optimal one-to-one
//!    assignment that minimizes total hue cost.
//! 4. Slots with no assigned cluster are left empty for synthesis to fill.
//!
//! # Why Hungarian over nearest-centroid?
//!
//! Greedy nearest-centroid can cause two image clusters to both prefer the
//! same slot (e.g. both a warm red and an orange cluster competing for
//! base08), leaving another slot (e.g. green) empty and falling back to
//! defaults. Hungarian gives a globally optimal solution that avoids this.
//!
//! # Why hue-first?
//!
//! Matching primarily on Oklch hue (not full ΔE) ensures that a dark warm
//! red is still assigned to red even if its L/C distance to the green anchor
//! is shorter in full Lab. This is the root cause of the red↔green swap in
//! naive generators.

use std::collections::HashMap;

use palette::{IntoColor, Oklch};

use crate::{
    cluster::Cluster,
    color::anchors::{HueAnchor, accent_anchors},
    palette::Base16Slot,
};

/// Minimum Oklch chroma for a cluster to be considered a "colorful" accent.
///
/// Clusters below this threshold are neutrals/grays and are excluded from
/// accent assignment. The threshold is intentionally low to allow muted
/// palettes (like Yellowstone) to contribute their modest chroma.
const MIN_ACCENT_CHROMA: f32 = 0.04;

/// A slot assignment: which cluster was matched to which hue slot.
#[derive(Debug, Clone)]
pub struct AccentAssignment {
    /// The base16 slot.
    pub slot: Base16Slot,

    /// The cluster assigned to this slot (if any).
    pub cluster: Option<Cluster>,

    /// The hue anchor for this slot.
    // stored for diagnostics and future use
    #[allow(dead_code)]
    pub anchor: HueAnchor,
}

/// Assigns image clusters to the 7 hue-assigned accent slots (base08..base0E).
///
/// Returns one `AccentAssignment` per accent slot. Slots that could not be
/// matched to a cluster have `cluster = None` — synthesis fills them later.
pub fn assign_accents(clusters: &[Cluster]) -> Vec<AccentAssignment> {
    let anchors = accent_anchors();

    // filter to colorful clusters only
    let colorful: Vec<&Cluster> = clusters
        .iter()
        .filter(|c| {
            let oklch: Oklch = c.centroid.into_color();
            oklch.chroma >= MIN_ACCENT_CHROMA
        })
        .collect();

    let n_clusters = colorful.len();
    let n_slots = anchors.len(); // always 7

    if n_clusters == 0 {
        // no colorful clusters at all — return empty assignments for synthesis
        return anchors
            .iter()
            .map(|&(slot, anchor)| AccentAssignment {
                slot,
                cluster: None,
                anchor,
            })
            .collect();
    }

    // build cost matrix as a flat Vec<u64> in row-major order (rows=clusters,
    // cols=slots). The hungarian crate requires integer costs, so we scale
    // the [0.0, 1.0] float cost to [0, 1000].
    let height = n_clusters;
    let width = n_slots;
    let mut flat_costs: Vec<u64> = vec![1000_u64; height * width];

    for (ci, cluster) in colorful.iter().enumerate() {
        let oklch: Oklch = cluster.centroid.into_color();
        let hue = oklch.hue.into_degrees();

        for (si, &(_, anchor)) in anchors.iter().enumerate() {
            // primary cost: normalized hue distance
            let hue_cost = anchor.assignment_cost(hue);

            // secondary tiebreaker: slightly prefer higher-weight clusters
            // by reducing cost for more populous clusters
            let weight_bonus = cluster.weight * 0.05;

            let cost = ((hue_cost - weight_bonus).clamp(0.0, 1.0) * 1000.0) as u64;
            flat_costs[ci * width + si] = cost;
        }
    }

    // run Hungarian algorithm (minimizes total cost)
    let assignment = hungarian::minimize(&flat_costs, height, width);

    // build a map from slot_index → cluster_index (reversed from assignment)
    let mut slot_to_cluster: HashMap<usize, usize> = HashMap::new();
    for (cluster_idx, slot_opt) in assignment.iter().enumerate() {
        if let Some(slot_idx) = slot_opt
            && cluster_idx < n_clusters
            && *slot_idx < n_slots
        {
            // only accept if the cost is not too high (i.e. the cluster
            // is actually in the right hue neighborhood)
            let oklch: Oklch = colorful[cluster_idx].centroid.into_color();
            let hue = oklch.hue.into_degrees();
            let anchor = anchors[*slot_idx].1;
            if anchor.assignment_cost(hue) <= 0.9 {
                slot_to_cluster.insert(*slot_idx, cluster_idx);
            }
        }
    }

    // build final assignments
    anchors
        .iter()
        .enumerate()
        .map(|(si, &(slot, anchor))| {
            let cluster = slot_to_cluster.get(&si).map(|&ci| colorful[ci].clone());
            AccentAssignment {
                slot,
                cluster,
                anchor,
            }
        })
        .collect()
}
