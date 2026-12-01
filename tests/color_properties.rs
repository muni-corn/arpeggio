//! Property tests for arpeggio's color pipeline.
//!
//! These tests do not require external image files. They verify the
//! mathematical and perceptual guarantees of the individual modules:
//!
//! - Gamut map: mapped colors are always in sRGB.
//! - APCA: white on black is high contrast; same color is zero contrast.
//! - Anchors: hue distances are circular and within expected ranges.
//! - Ramp: interpolated colors have monotonically ordered L values.
//! - Hungarian: accent assignments never swap red and green.

use ::palette::{IntoColor, Oklab, Oklch, Srgb};
use arpeggio::{
    cli::Polarity,
    cluster::Cluster,
    color::{
        anchors::{accent_anchors, anchor_for},
        contrast::{apca_lc, apca_lc_oklch},
        gamut::{is_in_srgb_gamut, map_to_srgb_gamut},
    },
    palette::{Base16Slot, neutrals::derive_neutrals, ramp::interpolate_ramp},
};

// --- gamut tests ---

#[test]
fn gamut_map_in_gamut_unchanged() {
    // a clearly in-gamut color should pass through unchanged
    let color = Oklch::new(0.5, 0.05, 120.0);
    let mapped = map_to_srgb_gamut(color);
    assert!(is_in_srgb_gamut(mapped));
    // L and hue should be preserved
    assert!((mapped.l - color.l).abs() < 0.001);
}

#[test]
fn gamut_map_result_is_always_in_gamut() {
    // all colors produced by the pipeline should end up in gamut after mapping
    let test_cases = [
        Oklch::new(0.5, 0.4, 29.0),   // red
        Oklch::new(0.7, 0.3, 105.0),  // yellow
        Oklch::new(0.6, 0.35, 135.0), // green
        Oklch::new(0.5, 0.35, 265.0), // blue
        Oklch::new(0.6, 0.3, 305.0),  // purple
    ];
    for color in test_cases {
        let mapped = map_to_srgb_gamut(color);
        assert!(
            is_in_srgb_gamut(mapped),
            "mapped color (H={:.0}) should be in gamut",
            color.hue.into_degrees()
        );
    }
}

#[test]
fn gamut_map_preserves_hue() {
    let color = Oklch::new(0.6, 0.45, 29.0); // vivid red, likely out of gamut
    let mapped = map_to_srgb_gamut(color);
    // hue should be preserved within a small tolerance
    let hue_diff = (mapped.hue.into_degrees() - color.hue.into_degrees()).abs();
    assert!(
        hue_diff < 0.5,
        "hue changed from {:.1} to {:.1}",
        color.hue.into_degrees(),
        mapped.hue.into_degrees()
    );
}

// --- APCA tests ---

#[test]
fn apca_white_on_black_is_high_contrast() {
    let white = Srgb::new(1f32, 1.0, 1.0);
    let black = Srgb::new(0f32, 0.0, 0.0);
    let lc = apca_lc(white, black);
    // white text on black background should be strongly positive (dark mode)
    assert!(lc.abs() > 100.0, "expected |Lc| > 100, got {lc}");
}

#[test]
fn apca_same_color_is_zero() {
    let gray = Srgb::new(0.5_f32, 0.5, 0.5);
    let lc = apca_lc(gray, gray);
    assert!(lc.abs() < 1.0, "expected Lc ≈ 0, got {lc}");
}

#[test]
fn apca_dark_mode_text_has_high_contrast() {
    // in dark mode: light text on dark bg → high |Lc|, sign depends on
    // convention
    let light_text = Oklch::new(0.85, 0.01, 0.0);
    let dark_bg = Oklch::new(0.18, 0.01, 0.0);
    let lc = apca_lc_oklch(light_text, dark_bg);
    // the contrast should be strong (|Lc| >> threshold) regardless of sign
    assert!(
        lc.abs() > 60.0,
        "expected |Lc| > 60 for dark mode, got {lc}"
    );
}

// --- anchor tests ---

#[test]
fn anchor_red_hue_is_near_29_degrees() {
    let anchor = anchor_for(Base16Slot::Base08);
    assert!(
        (anchor.hue - 29.0).abs() < 3.0,
        "red anchor hue = {}",
        anchor.hue
    );
}

#[test]
fn anchor_green_hue_is_between_120_and_150_degrees() {
    let anchor = anchor_for(Base16Slot::Base0B);
    assert!(
        anchor.hue >= 120.0 && anchor.hue <= 150.0,
        "green anchor hue = {}",
        anchor.hue
    );
}

#[test]
fn anchor_circular_distance_wraps_correctly() {
    let anchor = anchor_for(Base16Slot::Base08); // hue ≈ 29°
    // 350° is only 39° from 29° going the short way around
    let dist = anchor.circular_distance(350.0);
    assert!(
        dist < 45.0,
        "circular distance from 29° to 350° should be ~39°, got {dist}"
    );
    // going the direct way would be 321°, so the short way is clearly 39°
    assert!(dist < 180.0);
}

#[test]
fn all_accent_anchors_have_positive_half_width() {
    for (_, anchor) in accent_anchors() {
        assert!(anchor.half_width > 0.0);
    }
}

// --- ramp tests ---

fn make_test_clusters(l_values: &[f32]) -> Vec<Cluster> {
    l_values
        .iter()
        .map(|&l| Cluster {
            centroid: Oklab::new(l, 0.0, 0.0),
            weight: 1.0 / l_values.len() as f32,
        })
        .collect()
}

#[test]
fn ramp_lightness_is_monotonically_increasing_in_dark_mode() {
    let clusters = make_test_clusters(&[0.1, 0.2, 0.8, 0.9]);
    let neutrals = derive_neutrals(&clusters, Polarity::Dark);
    let ramp = interpolate_ramp(neutrals.background, neutrals.foreground, Polarity::Dark);

    let ls: Vec<f32> = ramp.iter().map(|(_, c)| c.l).collect();

    for window in ls.windows(2) {
        assert!(
            window[1] >= window[0] - 0.001,
            "ramp L is not monotonically increasing: {:.3} > {:.3}",
            window[0],
            window[1]
        );
    }
}

#[test]
fn ramp_has_exactly_6_steps() {
    let clusters = make_test_clusters(&[0.1, 0.9]);
    let neutrals = derive_neutrals(&clusters, Polarity::Dark);
    let ramp = interpolate_ramp(neutrals.background, neutrals.foreground, Polarity::Dark);
    assert_eq!(ramp.len(), 6, "expected 6 ramp steps, got {}", ramp.len());
}

#[test]
fn ramp_slots_are_base01_through_base06() {
    let clusters = make_test_clusters(&[0.1, 0.9]);
    let neutrals = derive_neutrals(&clusters, Polarity::Dark);
    let ramp = interpolate_ramp(neutrals.background, neutrals.foreground, Polarity::Dark);

    let expected = [
        Base16Slot::Base01,
        Base16Slot::Base02,
        Base16Slot::Base03,
        Base16Slot::Base04,
        Base16Slot::Base05,
        Base16Slot::Base06,
    ];

    for ((slot, _), expected_slot) in ramp.iter().zip(expected.iter()) {
        assert_eq!(slot, expected_slot);
    }
}

// --- neutral derivation tests ---

#[test]
fn dark_mode_background_is_darker_than_foreground() {
    let clusters = make_test_clusters(&[0.1, 0.3, 0.7, 0.9]);
    let neutrals = derive_neutrals(&clusters, Polarity::Dark);
    assert!(
        neutrals.background.l < neutrals.foreground.l,
        "bg.L={:.3} should be < fg.L={:.3}",
        neutrals.background.l,
        neutrals.foreground.l
    );
}

#[test]
fn light_mode_background_is_lighter_than_foreground() {
    let clusters = make_test_clusters(&[0.1, 0.3, 0.7, 0.9]);
    let neutrals = derive_neutrals(&clusters, Polarity::Light);
    assert!(
        neutrals.background.l > neutrals.foreground.l,
        "light bg.L={:.3} should be > fg.L={:.3}",
        neutrals.background.l,
        neutrals.foreground.l
    );
}

#[test]
fn neutrals_have_sufficient_apca_contrast() {
    let clusters = make_test_clusters(&[0.1, 0.3, 0.7, 0.9]);
    let neutrals = derive_neutrals(&clusters, Polarity::Dark);
    let lc = apca_lc_oklch(neutrals.foreground, neutrals.background);
    assert!(
        lc.abs() >= 70.0,
        "foreground vs background APCA |Lc| = {:.1}, expected >= 70",
        lc.abs()
    );
}

// --- hue swap regression test ---

#[test]
fn red_and_green_anchors_do_not_overlap() {
    let red_anchor = anchor_for(Base16Slot::Base08);
    let green_anchor = anchor_for(Base16Slot::Base0B);

    // a pure sRGB red → Oklch H ≈ 29° should be much closer to red anchor than
    // green
    let red_oklch: Oklch = Srgb::new(1f32, 0.0, 0.0).into_color();
    let red_hue = red_oklch.hue.into_degrees();

    let cost_to_red = red_anchor.assignment_cost(red_hue);
    let cost_to_green = green_anchor.assignment_cost(red_hue);

    assert!(
        cost_to_red < cost_to_green,
        "sRGB red (hue={red_hue:.1}°) should prefer red slot (cost={cost_to_red:.3}) over green \
         (cost={cost_to_green:.3})"
    );
}

#[test]
fn green_hue_prefers_green_slot_over_red() {
    let red_anchor = anchor_for(Base16Slot::Base08);
    let green_anchor = anchor_for(Base16Slot::Base0B);

    let green_oklch: Oklch = Srgb::new(0f32, 1.0, 0.0).into_color();
    let green_hue = green_oklch.hue.into_degrees();

    let cost_to_red = red_anchor.assignment_cost(green_hue);
    let cost_to_green = green_anchor.assignment_cost(green_hue);

    assert!(
        cost_to_green < cost_to_red,
        "sRGB green (hue={green_hue:.1}°) should prefer green slot (cost={cost_to_green:.3}) over \
         red (cost={cost_to_red:.3})"
    );
}
