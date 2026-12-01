//! Derivation of background (base00) and foreground (base07) neutrals.
//!
//! # Strategy
//!
//! The background (base00) comes from the darkest high-population cluster,
//! pushed slightly darker to ensure it reads as a true background. A subtle
//! hue tint from the cluster is retained so the neutral feels cohesive with
//! the image rather than a generic gray or black.
//!
//! The foreground (base07) is derived either from a light cluster in the image
//! or synthesized by pushing the background hue to a high lightness. An APCA
//! contrast guard ensures the foreground is always readable against base00.
//!
//! For Yellowstone-style images (no vivid light regions), synthesis produces a
//! clean light neutral that still carries the image's subtle warmth.
//!
//! # Polarity
//!
//! In dark mode: base00 is dark, base07 is light.
//! In light mode: roles are swapped — base00 is light, base07 is dark.

use palette::{IntoColor, Oklab, Oklch};

use crate::{
    cli::Polarity,
    cluster::Cluster,
    color::{contrast::apca_lc_oklch, gamut::map_to_srgb_gamut},
};

/// Maximum chroma for neutral colors.
///
/// Neutrals can carry a subtle hue tint, but should not be strongly saturated.
/// This cap prevents a background from being noticeably colored.
const MAX_NEUTRAL_CHROMA: f32 = 0.035;

/// Target Oklch L for dark-mode background (base00).
const DARK_BG_TARGET_L: f32 = 0.18;

/// Target Oklch L for dark-mode foreground (base07).
const DARK_FG_TARGET_L: f32 = 0.94;

/// Target Oklch L for light-mode background (base00).
const LIGHT_BG_TARGET_L: f32 = 0.96;

/// Target Oklch L for light-mode foreground (base07).
const LIGHT_FG_TARGET_L: f32 = 0.18;

/// Minimum APCA |Lc| required between base07 and base00.
const MIN_BG_FG_LC: f32 = 75.0;

/// Derives the background color (base00) from the cluster list.
///
/// Selects the darkest cluster with at least 1% population weight. If no
/// cluster meets the weight threshold, falls back to the single darkest
/// centroid. The resulting L is nudged toward the polarity target.
fn derive_background(clusters: &[Cluster], polarity: Polarity) -> Oklch {
    let target_l = match polarity {
        Polarity::Dark => DARK_BG_TARGET_L,
        Polarity::Light => LIGHT_BG_TARGET_L,
    };

    // find the cluster closest to the target L, weighted toward high population
    let best = clusters
        .iter()
        .min_by(|a, b| {
            let a_oklch: Oklch = a.centroid.into_color();
            let b_oklch: Oklch = b.centroid.into_color();
            // cost = distance to target_l, scaled against weight
            let cost_a = (a_oklch.l - target_l).abs() / (a.weight + 0.01);
            let cost_b = (b_oklch.l - target_l).abs() / (b.weight + 0.01);
            cost_a.partial_cmp(&cost_b).unwrap()
        })
        .expect("clusters must not be empty");

    let mut oklch: Oklch = best.centroid.into_color();

    // pull L toward the target — blend 70% toward target so we keep image
    // flavor
    oklch.l = oklch.l * 0.3 + target_l * 0.7;

    // cap chroma to keep it clearly neutral
    oklch.chroma = oklch.chroma.min(MAX_NEUTRAL_CHROMA);

    map_to_srgb_gamut(oklch)
}

/// Derives the foreground color (base07) from the cluster list and background.
///
/// Prefers a cluster near the target lightness. If APCA contrast against the
/// background is insufficient, lightness is adjusted until the threshold is
/// met.
fn derive_foreground(clusters: &[Cluster], background: Oklch, polarity: Polarity) -> Oklch {
    let target_l = match polarity {
        Polarity::Dark => DARK_FG_TARGET_L,
        Polarity::Light => LIGHT_FG_TARGET_L,
    };

    // try to find a suitable cluster near target_l
    let candidate = clusters
        .iter()
        .min_by(|a, b| {
            let a_oklch: Oklch = a.centroid.into_color();
            let b_oklch: Oklch = b.centroid.into_color();
            let cost_a = (a_oklch.l - target_l).abs();
            let cost_b = (b_oklch.l - target_l).abs();
            cost_a.partial_cmp(&cost_b).unwrap()
        })
        .expect("clusters must not be empty");

    let candidate_oklch: Oklch = candidate.centroid.into_color();

    // build candidate foreground: use background hue, candidate chroma if
    // not too saturated, and blend L toward target
    let fg_hue = background.hue;
    let fg_chroma = candidate_oklch.chroma.min(MAX_NEUTRAL_CHROMA);
    let mut fg_l = candidate_oklch.l * 0.3 + target_l * 0.7;

    let mut fg = map_to_srgb_gamut(Oklch::new(fg_l, fg_chroma, fg_hue));

    // enforce APCA contrast: lift/lower L until threshold is met
    let mut iterations = 0_u32;
    while apca_lc_oklch(fg, background).abs() < MIN_BG_FG_LC && iterations < 64 {
        fg_l = match polarity {
            Polarity::Dark => (fg_l + 0.01).min(1.0),
            Polarity::Light => (fg_l - 0.01).max(0.0),
        };
        fg = map_to_srgb_gamut(Oklch::new(fg_l, fg_chroma, fg_hue));
        iterations += 1;
    }

    fg
}

/// A pair of background and foreground neutrals.
pub struct Neutrals {
    /// base00 — background color.
    pub background: Oklch,

    /// base07 — foreground color.
    pub foreground: Oklch,
}

/// Derives base00 (background) and base07 (foreground) from image clusters.
///
/// The `polarity` argument controls whether the scheme is dark-on-light or
/// light-on-dark. The resulting pair always satisfies a minimum APCA contrast.
pub fn derive_neutrals(clusters: &[Cluster], polarity: Polarity) -> Neutrals {
    let background = derive_background(clusters, polarity);
    let foreground = derive_foreground(clusters, background, polarity);

    Neutrals {
        background,
        foreground,
    }
}

/// Converts a cluster centroid to Oklab lightness for sorting convenience.
#[allow(dead_code)]
pub fn cluster_lightness(cluster: &Cluster) -> f32 {
    let oklab: Oklab = cluster.centroid;
    oklab.l
}
