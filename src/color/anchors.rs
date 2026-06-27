//! Calibrated Oklch hue anchors for base16 accent slots.
//!
//! Hue angles are empirically derived from sRGB primaries converted through
//! palette's Oklch implementation. Oklch hue differs significantly from HSV
//! (e.g. red is ~29° in Oklch, not 0°), so these anchors are measured rather
//! than assumed.
//!
//! Each accent slot also has an acceptance half-width (in degrees) used as a
//! weighting factor during Hungarian assignment. Slots with similar hues (e.g.
//! orange and yellow) have narrower bands to avoid cross-assignment.

use crate::palette::Base16Slot;

/// An Oklch hue anchor for a single base16 accent slot.
#[derive(Debug, Clone, Copy)]
pub struct HueAnchor {
    /// The canonical Oklch hue angle in degrees (0..360).
    pub hue: f32,

    /// Half-width of the acceptance band in degrees. Smaller values make the
    /// slot more selective; larger values tolerate more hue drift.
    pub half_width: f32,
}

impl HueAnchor {
    /// Returns the hue distance (0..180) from this anchor to the given hue.
    ///
    /// Uses circular distance so 5° and 355° are 10° apart.
    pub fn circular_distance(&self, hue: f32) -> f32 {
        let diff = (hue - self.hue).rem_euclid(360.0);
        if diff > 180.0 { 360.0 - diff } else { diff }
    }

    /// Returns a cost in [0, 1] for assigning a cluster at `hue` to this slot.
    ///
    /// Cost = 0.0 means perfect match (same hue). Cost = 1.0 means the hue
    /// is at or beyond the half-width boundary. Costs are used as the input
    /// matrix for the Hungarian assignment algorithm.
    pub fn assignment_cost(&self, hue: f32) -> f32 {
        let dist = self.circular_distance(hue);
        (dist / self.half_width).min(1.0)
    }
}

/// Returns the calibrated hue anchor for the given base16 accent slot.
///
/// # Panics
/// Panics if called with a non-accent slot (base00..base07).
///
/// # Example
/// ```ignore
/// let a = anchor_for(Base16Slot::Base08);
/// assert!((a.hue - 29.0).abs() < 5.0); // red is ~29° in Oklch
/// ```
pub fn anchor_for(slot: Base16Slot) -> HueAnchor {
    // Hue angles calibrated from sRGB primaries via palette::Oklch::from_color.
    // Half-widths chosen so adjacent anchors don't overlap at their midpoints.
    match slot {
        // red: sRGB pure red → Oklch H=29.2°
        Base16Slot::Base08 => HueAnchor {
            hue: 29.0,
            half_width: 18.0,
        },

        // orange: sRGB orange (1,0.5,0) → 52.8°; sits between red (29°) and
        // yellow (105°), so band is moderate
        Base16Slot::Base09 => HueAnchor {
            hue: 52.0,
            half_width: 22.0,
        },

        // yellow: sRGB pure yellow → 109.8°, olive yellows cluster at ~95-106°;
        // anchor at 105° as a compromise
        Base16Slot::Base0A => HueAnchor {
            hue: 105.0,
            half_width: 28.0,
        },

        // green: sRGB pure green → 142.5°, muted greens at ~120-130°;
        // anchor at 135° with a wide band to capture olive-to-vivid range
        Base16Slot::Base0B => HueAnchor {
            hue: 135.0,
            half_width: 32.0,
        },

        // aqua/cyan: sRGB pure cyan → 194.8°, very stable across saturation
        Base16Slot::Base0C => HueAnchor {
            hue: 195.0,
            half_width: 25.0,
        },

        // blue: sRGB pure blue → 264.1°, navy/muted blues cluster at ~265-270°
        Base16Slot::Base0D => HueAnchor {
            hue: 265.0,
            half_width: 30.0,
        },

        // purple: sRGB vivid purple → 293.8°; magentas/pinks extend to ~330°;
        // anchor at 305° with a wide band to cover the full purple-to-magenta
        // range without encroaching on red (29°)
        Base16Slot::Base0E => HueAnchor {
            hue: 305.0,
            half_width: 40.0,
        },

        // brown (base0F): not assigned via Hungarian hue-matching; synthesized
        // from the orange/red clusters at lower L and C. This anchor is used
        // only as a tiebreaker when a dark-orange cluster is present.
        Base16Slot::Base0F => HueAnchor {
            hue: 55.0,
            half_width: 20.0,
        },

        _ => panic!("anchor_for called on non-accent slot {slot:?}"),
    }
}

/// Returns anchors for all 7 hue-assigned accent slots (base08..base0E).
///
/// Base0F (brown) is excluded because it is derived, not hue-assigned.
pub fn accent_anchors() -> [(Base16Slot, HueAnchor); 7] {
    [
        (Base16Slot::Base08, anchor_for(Base16Slot::Base08)),
        (Base16Slot::Base09, anchor_for(Base16Slot::Base09)),
        (Base16Slot::Base0A, anchor_for(Base16Slot::Base0A)),
        (Base16Slot::Base0B, anchor_for(Base16Slot::Base0B)),
        (Base16Slot::Base0C, anchor_for(Base16Slot::Base0C)),
        (Base16Slot::Base0D, anchor_for(Base16Slot::Base0D)),
        (Base16Slot::Base0E, anchor_for(Base16Slot::Base0E)),
    ]
}
