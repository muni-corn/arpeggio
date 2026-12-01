//! Base16 palette type and the Base16 slot enum.

pub mod accents;
pub mod harmonize;
pub mod neutrals;
pub mod ramp;
pub mod synthesis;

use std::collections::HashMap;

use palette::{FromColor, Oklch, Srgb};

/// A base16 color slot, named following the tinted-theming base16 convention.
///
/// The canonical semantic meanings per the base16 spec:
/// - `Base00` - default background
/// - `Base01` - lighter background (status bars, line highlights)
/// - `Base02` - selection background
/// - `Base03` - comments, invisibles, line highlighting
/// - `Base04` - dark foreground (status bars)
/// - `Base05` - default foreground, caret, delimiters, operators
/// - `Base06` - light foreground (not often used)
/// - `Base07` - light background (not often used)
/// - `Base08` - variables, xml tags, markup link text, markup lists, diff
///   deleted (red)
/// - `Base09` - integers, boolean, constants, xml attributes, markup link url
///   (orange)
/// - `Base0A` - classes, markup bold, search text background (yellow)
/// - `Base0B` - strings, inherited class, markup code, diff inserted (green)
/// - `Base0C` - support, regular expressions, escape characters, markup quotes
///   (aqua/cyan)
/// - `Base0D` - functions, methods, attribute ids, headings (blue)
/// - `Base0E` - keywords, storage, selector, markup italic, diff changed
///   (purple)
/// - `Base0F` - deprecated, opening/closing embedded language tags (brown)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Base16Slot {
    Base00,
    Base01,
    Base02,
    Base03,
    Base04,
    Base05,
    Base06,
    Base07,
    Base08,
    Base09,
    Base0A,
    Base0B,
    Base0C,
    Base0D,
    Base0E,
    Base0F,
}

impl Base16Slot {
    /// Returns all 16 slots in canonical order.
    // used in tests for iterating all slots
    #[allow(dead_code)]
    pub fn all() -> [Self; 16] {
        [
            Self::Base00,
            Self::Base01,
            Self::Base02,
            Self::Base03,
            Self::Base04,
            Self::Base05,
            Self::Base06,
            Self::Base07,
            Self::Base08,
            Self::Base09,
            Self::Base0A,
            Self::Base0B,
            Self::Base0C,
            Self::Base0D,
            Self::Base0E,
            Self::Base0F,
        ]
    }

    /// Returns the canonical base16 key string (e.g. `"base00"`).
    pub fn as_key(&self) -> &'static str {
        match self {
            Self::Base00 => "base00",
            Self::Base01 => "base01",
            Self::Base02 => "base02",
            Self::Base03 => "base03",
            Self::Base04 => "base04",
            Self::Base05 => "base05",
            Self::Base06 => "base06",
            Self::Base07 => "base07",
            Self::Base08 => "base08",
            Self::Base09 => "base09",
            Self::Base0A => "base0A",
            Self::Base0B => "base0B",
            Self::Base0C => "base0C",
            Self::Base0D => "base0D",
            Self::Base0E => "base0E",
            Self::Base0F => "base0F",
        }
    }

    /// Returns true if this slot is an accent color (base08..base0F).
    // used in tests for palette validation
    #[allow(dead_code)]
    pub fn is_accent(&self) -> bool {
        matches!(
            self,
            Self::Base08
                | Self::Base09
                | Self::Base0A
                | Self::Base0B
                | Self::Base0C
                | Self::Base0D
                | Self::Base0E
                | Self::Base0F
        )
    }

    /// Returns true if this slot is a neutral (base00..base07).
    // used in tests for palette validation
    #[allow(dead_code)]
    pub fn is_neutral(&self) -> bool {
        !self.is_accent()
    }
}

/// A complete base16 palette, storing each slot as an Oklch color.
///
/// Oklch is the primary working space throughout the pipeline. Colors are
/// converted to sRGB only at output time.
#[derive(Debug, Clone)]
pub struct Palette {
    colors: HashMap<Base16Slot, Oklch>,
}

impl Palette {
    /// Creates a new, empty palette.
    pub fn new() -> Self {
        Self {
            colors: HashMap::new(),
        }
    }

    /// Inserts a color for the given slot.
    pub fn set(&mut self, slot: Base16Slot, color: Oklch) {
        self.colors.insert(slot, color);
    }

    /// Returns the color for the given slot, if set.
    // used in tests for palette validation
    #[allow(dead_code)]
    pub fn get(&self, slot: Base16Slot) -> Option<Oklch> {
        self.colors.get(&slot).copied()
    }

    /// Returns true if all 16 slots are populated.
    // used in tests for palette validation
    #[allow(dead_code)]
    pub fn is_complete(&self) -> bool {
        Base16Slot::all()
            .iter()
            .all(|s| self.colors.contains_key(s))
    }

    /// Returns an iterator over all set (slot, color) pairs.
    // used in tests for palette validation
    #[allow(dead_code)]
    pub fn iter(&self) -> impl Iterator<Item = (Base16Slot, Oklch)> + '_ {
        self.colors.iter().map(|(&slot, &color)| (slot, color))
    }

    /// Converts all colors to sRGB hex strings, keyed by canonical base16 key.
    ///
    /// Chroma-clips any out-of-gamut colors by reducing chroma until in-gamut,
    /// preserving hue and lightness. This is handled in the gamut module during
    /// harmonization, so this conversion clamps as a final safety net only.
    pub fn to_hex_map(&self) -> HashMap<&'static str, String> {
        self.colors
            .iter()
            .map(|(&slot, &oklch)| {
                let srgb: Srgb = Srgb::from_color(oklch);
                // clamp as final safety net; gamut map should have handled this
                // already
                let r = (srgb.red.clamp(0.0, 1.0) * 255.0).round() as u8;
                let g = (srgb.green.clamp(0.0, 1.0) * 255.0).round() as u8;
                let b = (srgb.blue.clamp(0.0, 1.0) * 255.0).round() as u8;
                (slot.as_key(), format!("{r:02x}{g:02x}{b:02x}"))
            })
            .collect()
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::new()
    }
}
