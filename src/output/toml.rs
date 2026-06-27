//! Raw hex map TOML output format.

use std::io::Write;

use crate::palette::Palette;

/// Renders a palette as a flat TOML hex map.
///
/// Colors are sorted in canonical base16 slot order and emitted as lowercase
/// 6-character hex strings without a leading `#`.
pub fn render_toml(palette: &Palette) -> String {
    let hex = palette.to_hex_map();

    let slots = [
        "base00", "base01", "base02", "base03", "base04", "base05", "base06", "base07", "base08",
        "base09", "base0A", "base0B", "base0C", "base0D", "base0E", "base0F",
    ];

    let mut out = String::new();
    for slot in &slots {
        let color = hex.get(slot).map(String::as_str).unwrap_or("000000");
        out.push_str(&format!("{slot} = \"{color}\"\n"));
    }

    out
}

/// Writes a TOML hex map palette to the given writer.
pub fn write_toml(writer: &mut dyn Write, palette: &Palette) -> std::io::Result<()> {
    let toml = render_toml(palette);
    writer.write_all(toml.as_bytes())
}
