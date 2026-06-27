//! APCA contrast normalization and chroma harmonization for accent colors.
//!
//! After assignment and synthesis, accent colors may:
//! - Fall below the minimum APCA contrast against the background.
//! - Have wildly varying chroma that looks inconsistent.
//! - Be outside the sRGB gamut due to synthesis at high chroma.
//!
//! Harmonization fixes all three:
//! 1. **Gamut map** every accent (chroma reduction at fixed L and H).
//! 2. **Contrast lift**: step L up (dark mode) or down (light mode) until APCA
//!    |Lc| >= threshold against the background.
//! 3. **Vibrancy scaling**: scale chroma toward the image median by a
//!    user-controlled vibrancy factor. For Yellowstone (vibrancy=0.6), this
//!    keeps accents muted; for you_and_me (vibrancy=0.85), they stay vivid.

use palette::Oklch;

use crate::{
    cli::Polarity,
    color::{contrast::apca_lc_oklch, gamut::map_to_srgb_gamut},
};

/// Maximum L steps allowed when lifting contrast, to avoid blowing out colors.
const MAX_LIFT_STEPS: u32 = 80;

/// Step size for L when lifting contrast.
const LIFT_STEP: f32 = 0.01;

/// Applies gamut mapping, contrast lifting, and vibrancy scaling to a single
/// accent color.
///
/// # Arguments
/// - `accent` - the accent color in Oklch
/// - `background` - base00 in Oklch (used for APCA computation)
/// - `polarity` - dark or light scheme
/// - `min_contrast` - minimum APCA |Lc| required
/// - `vibrancy` - chroma scale factor in [0.0, 1.0]
/// - `target_chroma` - the median chroma of the image's found accent clusters
pub fn harmonize_accent(
    accent: Oklch,
    background: Oklch,
    polarity: Polarity,
    min_contrast: f32,
    vibrancy: f32,
    target_chroma: f32,
) -> Oklch {
    // step 1: gamut map first so contrast computation is in-gamut
    let mut color = map_to_srgb_gamut(accent);

    // step 2: vibrancy scaling — blend chroma between the image median and
    // the color's own chroma, controlled by the vibrancy factor
    // vibrancy=1.0 keeps original; vibrancy=0.0 goes fully to median
    let blended_chroma = color.chroma * vibrancy + target_chroma * (1.0 - vibrancy);
    color.chroma = blended_chroma.max(0.0);
    color = map_to_srgb_gamut(color);

    // step 3: contrast lift — push L until APCA threshold is met
    let lc = apca_lc_oklch(color, background);
    if lc.abs() < min_contrast {
        for _ in 0..MAX_LIFT_STEPS {
            // in dark mode: text is lighter than bg → increase L
            // in light mode: text is darker than bg → decrease L
            color.l = match polarity {
                Polarity::Dark => (color.l + LIFT_STEP).min(1.0),
                Polarity::Light => (color.l - LIFT_STEP).max(0.0),
            };
            color = map_to_srgb_gamut(color);

            if apca_lc_oklch(color, background).abs() >= min_contrast {
                break;
            }
        }
    }

    color
}

/// Harmonizes all accent colors in a palette against the background.
///
/// `accents` is a slice of (slot, Oklch) pairs. Returns the same pairs with
/// harmonized colors.
///
/// `target_chroma` should be the median chroma of the image's directly found
/// accent clusters (excluding synthesized ones, which have weight=0).
pub fn harmonize_accents(
    accents: &[(crate::palette::Base16Slot, Oklch)],
    background: Oklch,
    polarity: Polarity,
    min_contrast: f32,
    vibrancy: f32,
    target_chroma: f32,
) -> Vec<(crate::palette::Base16Slot, Oklch)> {
    accents
        .iter()
        .map(|&(slot, color)| {
            let harmonized = harmonize_accent(
                color,
                background,
                polarity,
                min_contrast,
                vibrancy,
                target_chroma,
            );
            (slot, harmonized)
        })
        .collect()
}
