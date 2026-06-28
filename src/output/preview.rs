//! Terminal color preview using ANSI 24-bit true-color escape codes.
//!
//! Renders two rows of colored swatches to any writer (typically stderr):
//! - Row 1: neutrals base00..base07
//! - Row 2: accents  base08..base0F
//!
//! Each swatch is a filled block followed by the slot name and hex value.
//! This does not check whether the terminal supports true color; if it does
//! not, the escape codes will appear as garbage. Most modern terminals
//! (kitty, alacritty, foot, wezterm, iTerm2, Windows Terminal) support it.

use std::io::{self, Write};

use crate::palette::{Base16Slot, Palette};

/// Width of each color swatch in terminal cells.
const SWATCH_WIDTH: usize = 6;

/// ANSI reset escape code.
const RESET: &str = "\x1b[0m";

/// Returns an ANSI escape sequence that sets the background to the given
/// sRGB color (as 8-bit per channel).
fn bg(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[48;2;{r};{g};{b}m")
}

/// Returns an ANSI escape sequence that sets the foreground to the given
/// sRGB color (as 8-bit per channel).
fn fg(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{r};{g};{b}m")
}

/// A parsed swatch: hex string and raw r/g/b bytes.
struct Swatch {
    hex: String,
    r: u8,
    g: u8,
    b: u8,
}

/// Parses a 6-char lowercase hex string (no '#') into an (r, g, b) triple.
fn parse_hex(hex: &str) -> (u8, u8, u8) {
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    (r, g, b)
}

/// Collects swatches for a given list of slots from the palette hex map.
fn collect_swatches<'a>(
    hex_map: &'a std::collections::HashMap<&'static str, String>,
    slots: &[(&'static str, &'static str)],
) -> Vec<(&'a str, Swatch)> {
    slots
        .iter()
        .map(|&(key, label)| {
            let hex = hex_map
                .get(key)
                .map(String::as_str)
                .unwrap_or("000000")
                .to_owned();
            let (r, g, b) = parse_hex(&hex);
            (label, Swatch { hex, r, g, b })
        })
        .collect()
}

/// Renders a single row of swatches to the writer.
///
/// Three physical lines are written per row:
/// 1. The colored blocks.
/// 2. The slot labels (in the swatch color for a subtle tint).
/// 3. The hex values (in the swatch color for a subtle tint).
fn write_row(writer: &mut dyn Write, swatches: &[(&str, Swatch)]) -> io::Result<()> {
    // line 1: colored blocks
    for (_, sw) in swatches {
        write!(
            writer,
            "{}{}{RESET} ",
            bg(sw.r, sw.g, sw.b),
            " ".repeat(SWATCH_WIDTH)
        )?;
    }
    writeln!(writer)?;

    // line 2: slot labels in the swatch color
    for (label, sw) in swatches {
        // pad/truncate label to SWATCH_WIDTH
        let padded = format!("{label:<width$}", width = SWATCH_WIDTH);
        write!(writer, "{}{padded}{RESET} ", fg(sw.r, sw.g, sw.b))?;
    }
    writeln!(writer)?;

    // line 3: hex values in the swatch color
    for (_, sw) in swatches {
        write!(
            writer,
            "{}{:<width$}{RESET} ",
            fg(sw.r, sw.g, sw.b),
            sw.hex,
            width = SWATCH_WIDTH
        )?;
    }
    writeln!(writer)?;

    Ok(())
}

/// Writes a two-row terminal color preview to `writer`.
///
/// The preview is intended for stderr so it does not pollute piped output.
/// Row 1 shows the neutral ramp (base00..base07).
/// Row 2 shows the accent colors (base08..base0F).
pub fn write_preview(writer: &mut dyn Write, palette: &Palette) -> io::Result<()> {
    let hex_map = palette.to_hex_map();

    let neutrals: &[(&str, &str)] = &[
        ("base00", "base00"),
        ("base01", "base01"),
        ("base02", "base02"),
        ("base03", "base03"),
        ("base04", "base04"),
        ("base05", "base05"),
        ("base06", "base06"),
        ("base07", "base07"),
    ];

    let accents: &[(&str, &str)] = &[
        ("base08", "red   "),
        ("base09", "orange"),
        ("base0A", "yellow"),
        ("base0B", "green "),
        ("base0C", "aqua  "),
        ("base0D", "blue  "),
        ("base0E", "purple"),
        ("base0F", "brown "),
    ];

    // section header for neutrals
    writeln!(writer, "\n neutrals")?;
    let neutral_swatches = collect_swatches(&hex_map, neutrals);
    write_row(writer, &neutral_swatches)?;

    // section header for accents
    writeln!(writer, "\n accents")?;
    let accent_swatches = collect_swatches(&hex_map, accents);
    write_row(writer, &accent_swatches)?;

    writeln!(writer)?;
    Ok(())
}

/// Returns the hex string for a slot from the palette, or `"000000"` if unset.
#[allow(dead_code)]
pub fn slot_hex(palette: &Palette, slot: Base16Slot) -> String {
    palette
        .to_hex_map()
        .get(slot.as_key())
        .cloned()
        .unwrap_or_else(|| "000000".to_owned())
}
