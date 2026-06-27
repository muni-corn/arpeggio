//! Chroma-reduction sRGB gamut mapping preserving hue and lightness.
//!
//! When an Oklch color lies outside the sRGB gamut, the naive approach of
//! clamping per-channel distorts both hue and lightness. This module uses
//! a binary-search chroma reduction that holds L and H fixed, reducing C
//! until the color is in-gamut. This preserves the perceptual identity of
//! the color — a vivid green stays green, just less vivid.

use palette::{IntoColor, LinSrgb, Oklch};

/// Tolerance for the binary-search gamut boundary (in Oklch chroma units).
const GAMUT_EPSILON: f32 = 0.0001;

/// Maximum iterations for the binary search.
const MAX_ITER: u32 = 32;

/// Returns true if the given Oklch color is within the sRGB gamut.
///
/// Gamut checking must be done in the linear-light domain (`LinSrgb`) before
/// the sRGB transfer function is applied. After gamma encoding, channel values
/// are clamped implicitly by the power function, masking out-of-gamut colors.
/// Checking `LinSrgb` channels gives the correct, unclamped result.
pub fn is_in_srgb_gamut(color: Oklch) -> bool {
    let lin: LinSrgb = color.into_color();
    lin.red >= -GAMUT_EPSILON
        && lin.red <= 1.0 + GAMUT_EPSILON
        && lin.green >= -GAMUT_EPSILON
        && lin.green <= 1.0 + GAMUT_EPSILON
        && lin.blue >= -GAMUT_EPSILON
        && lin.blue <= 1.0 + GAMUT_EPSILON
}

/// Maps an Oklch color into the sRGB gamut by reducing chroma at fixed L and H.
///
/// If the color is already in-gamut, it is returned unchanged. Otherwise,
/// binary search finds the maximum chroma C in [0, original_C] that remains
/// within the sRGB gamut.
///
/// This approach preserves hue and lightness, only sacrificing saturation.
/// It is preferred over per-channel clamping because clamping shifts hue
/// (e.g. clamping a vivid cyan can turn it green or blue).
pub fn map_to_srgb_gamut(color: Oklch) -> Oklch {
    if is_in_srgb_gamut(color) {
        return color;
    }

    // achromatic fallback: if even C=0 is somehow broken, just keep L
    let achromatic = Oklch::new(color.l.clamp(0.0, 1.0), 0.0, color.hue);
    if !is_in_srgb_gamut(achromatic) {
        return achromatic;
    }

    // binary search for the maximum in-gamut chroma
    let mut lo = 0f32;
    let mut hi = color.chroma;

    for _ in 0..MAX_ITER {
        let mid = (lo + hi) * 0.5;
        let candidate = Oklch::new(color.l, mid, color.hue);

        if is_in_srgb_gamut(candidate) {
            lo = mid;
        } else {
            hi = mid;
        }

        if hi - lo < GAMUT_EPSILON {
            break;
        }
    }

    Oklch::new(color.l, lo, color.hue)
}

/// Maps an entire slice of Oklch colors into the sRGB gamut in-place.
// used in tests and future batch processing
#[allow(dead_code)]
pub fn map_slice_to_srgb_gamut(colors: &mut [Oklch]) {
    for color in colors.iter_mut() {
        *color = map_to_srgb_gamut(*color);
    }
}
