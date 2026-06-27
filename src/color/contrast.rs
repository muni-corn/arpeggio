//! APCA (Advanced Perceptual Contrast Algorithm) contrast calculation.
//!
//! APCA-W3 (as of 0.0.98G-4g) is the contrast model proposed for WCAG 3. It
//! is significantly more perceptually accurate than WCAG 2.x, especially for
//! dark-mode interfaces and low-lightness text.
//!
//! Reference: <https://github.com/Myndex/apca-w3>
//!
//! # Polarity
//!
//! APCA Lc is a *signed* value. Positive Lc means lighter text on darker
//! background (normal polarity); negative means darker text on lighter
//! background. Magnitude indicates contrast strength.
//!
//! # Thresholds (approximate)
//! - |Lc| >= 75 — body text
//! - |Lc| >= 60 — large text, UI components
//! - |Lc| >= 45 — large bold text, placeholder text
//! - |Lc| >= 30 — non-text decorative elements

use palette::{IntoColor, Oklch, Srgb};

/// Minimum absolute Lc required for accent colors against the background.
///
/// 45 covers large bold UI text and syntax highlighting elements well.
// used in tests for palette validation
#[allow(dead_code)]
pub const MIN_ACCENT_LC: f32 = 45.0;

/// Minimum absolute Lc required for the base03 comment color (foreground on
/// background). This is deliberately relaxed from accent minimums because
/// comments are intentionally de-emphasized.
pub const MIN_COMMENT_LC: f32 = 30.0;

/// Minimum absolute Lc required for foreground (base05) against background.
// used in tests for palette validation
#[allow(dead_code)]
pub const MIN_FG_LC: f32 = 75.0;

// APCA-W3 constants (0.0.98G-4g spec)
const S_TRC: f32 = 2.4;
const LOW_CLIP: f32 = 0.022;
const LOW_EXP: f32 = 1.414;
const NORM_BG: f32 = 0.56;
const NORM_TXT: f32 = 0.57;
const REV_BG: f32 = 0.65;
const REV_TXT: f32 = 0.62;
const SCALE: f32 = 1.14;
const BLACK_CLAMP: f32 = 0.1;
const DELTA_Y_MIN: f32 = 0.0005;
const OFFSET: f32 = 0.027;

/// Converts a single linearized sRGB channel from the encoded
/// (gamma-compressed) value. Uses the APCA-specified 2.4 exponent (sRGB
/// piecewise ignored for simplicity; the error is negligible for contrast
/// purposes).
fn linearize(channel: f32) -> f32 {
    channel.abs().powf(S_TRC)
}

/// Computes the APCA relative luminance Y for an sRGB color.
///
/// This is not standard WCAG relative luminance — it uses APCA's specific
/// sRGB coefficients and the 2.4 TRC.
fn apca_luminance(srgb: Srgb) -> f32 {
    // sRGB → linear, APCA coefficients
    let r = linearize(srgb.red);
    let g = linearize(srgb.green);
    let b = linearize(srgb.blue);

    // APCA uses slightly different luminance coefficients than CIE
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;

    // soft black clamp: correct for "dead zone" near black
    if y < LOW_CLIP {
        y + (LOW_CLIP - y).powf(LOW_EXP)
    } else {
        y
    }
}

/// Computes the APCA Lc (lightness contrast) between a text color and a
/// background color.
///
/// Returns a signed value in approximately [-110, 110]. Positive means the
/// text is lighter than the background (standard dark-mode scenario). Negative
/// means the text is darker (light-mode scenario).
///
/// # Arguments
/// - `text` - the foreground/text color
/// - `bg` - the background color
pub fn apca_lc(text: Srgb, bg: Srgb) -> f32 {
    let y_txt = apca_luminance(text);
    let y_bg = apca_luminance(bg);

    // skip if the luminance difference is negligible
    if (y_bg - y_txt).abs() < DELTA_Y_MIN {
        return 0.0;
    }

    let (s_apc, polarity) = if y_bg > y_txt {
        // normal polarity: lighter bg, darker text
        let s = y_bg.powf(NORM_BG) - y_txt.powf(NORM_TXT);
        (s, 1f32)
    } else {
        // reverse polarity: darker bg, lighter text (dark mode text)
        let s = y_bg.powf(REV_BG) - y_txt.powf(REV_TXT);
        (s, -1f32)
    };

    // apply scale and soft clamp near zero
    if s_apc.abs() < BLACK_CLAMP {
        0.0
    } else {
        (s_apc * SCALE - polarity * OFFSET) * 100.0
    }
}

/// Computes the APCA Lc between two Oklch colors.
///
/// Converts to sRGB internally. Out-of-gamut values are clamped before
/// luminance computation, which is acceptable because the gamut map should
/// have already brought colors in-gamut before this is called.
pub fn apca_lc_oklch(text: Oklch, bg: Oklch) -> f32 {
    let text_srgb: Srgb = text.into_color();
    let bg_srgb: Srgb = bg.into_color();

    // clamp as safety net; gamut map should handle this upstream
    let text_clamped = Srgb::new(
        text_srgb.red.clamp(0.0, 1.0),
        text_srgb.green.clamp(0.0, 1.0),
        text_srgb.blue.clamp(0.0, 1.0),
    );
    let bg_clamped = Srgb::new(
        bg_srgb.red.clamp(0.0, 1.0),
        bg_srgb.green.clamp(0.0, 1.0),
        bg_srgb.blue.clamp(0.0, 1.0),
    );

    apca_lc(text_clamped, bg_clamped)
}

/// Returns true if `text` has sufficient contrast against `bg` for accent
/// use (syntax highlighting, UI elements).
// used in tests for palette validation
#[allow(dead_code)]
pub fn has_accent_contrast(text: Oklch, bg: Oklch) -> bool {
    apca_lc_oklch(text, bg).abs() >= MIN_ACCENT_LC
}

/// Returns true if `text` has sufficient contrast against `bg` for body
/// foreground use (base05).
// used in tests for palette validation
#[allow(dead_code)]
pub fn has_fg_contrast(text: Oklch, bg: Oklch) -> bool {
    apca_lc_oklch(text, bg).abs() >= MIN_FG_LC
}
