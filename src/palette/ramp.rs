//! Interpolation of base01-base06 ramp between background and foreground.
//!
//! # Strategy
//!
//! The base01..base06 neutrals are interpolated linearly in Oklab between
//! base00 (background) and base07 (foreground). Linear interpolation in Oklab
//! is perceptually smooth — no hue shifts or perceptual brightness jumps.
//!
//! # Contrast guard for base03 (comments)
//!
//! base03 is the comment color in most base16 themes. It must have enough
//! contrast against the background to be legible, but is intentionally
//! de-emphasized. The minimum APCA |Lc| for base03 is 30 (relaxed from the
//! 45 used for accents). If the interpolated base03 falls below this, its L
//! is adjusted.

use palette::{IntoColor, Oklab, Oklch};

use crate::{
    cli::Polarity,
    color::{
        contrast::{MIN_COMMENT_LC, apca_lc_oklch},
        gamut::map_to_srgb_gamut,
    },
    palette::Base16Slot,
};

/// Interpolates a single Oklab color at `t` between `a` and `b`.
fn lerp_oklab(a: Oklab, b: Oklab, t: f32) -> Oklab {
    Oklab::new(
        a.l + (b.l - a.l) * t,
        a.a + (b.a - a.a) * t,
        a.b + (b.b - a.b) * t,
    )
}

/// Generates base01..base06 by linearly interpolating between base00 and base07
/// in Oklab space.
///
/// Returns a vec of (slot, Oklch) pairs, one per intermediate neutral slot,
/// in order base01..base06.
///
/// The `polarity` argument is used only for the base03 contrast correction:
/// in dark mode, L is lifted; in light mode, it is lowered.
pub fn interpolate_ramp(
    background: Oklch,
    foreground: Oklch,
    polarity: Polarity,
) -> Vec<(Base16Slot, Oklch)> {
    let bg_lab: Oklab = background.into_color();
    let fg_lab: Oklab = foreground.into_color();

    // 8 steps total (base00=0, base01..base06, base07=7)
    let slots = [
        (Base16Slot::Base01, 1f32 / 7.0),
        (Base16Slot::Base02, 2.0 / 7.0),
        (Base16Slot::Base03, 3.0 / 7.0),
        (Base16Slot::Base04, 4.0 / 7.0),
        (Base16Slot::Base05, 5.0 / 7.0),
        (Base16Slot::Base06, 6.0 / 7.0),
    ];

    slots
        .iter()
        .map(|&(slot, t)| {
            let lab = lerp_oklab(bg_lab, fg_lab, t);
            let mut oklch: Oklch = lab.into_color();

            // base03 contrast guard: ensure comments are at least minimally
            // legible
            if slot == Base16Slot::Base03 {
                let mut iter = 0_u32;
                while apca_lc_oklch(oklch, background).abs() < MIN_COMMENT_LC && iter < 40 {
                    oklch.l = match polarity {
                        Polarity::Dark => (oklch.l + 0.01).min(1.0),
                        Polarity::Light => (oklch.l - 0.01).max(0.0),
                    };
                    iter += 1;
                }
            }

            (slot, map_to_srgb_gamut(oklch))
        })
        .collect()
}
