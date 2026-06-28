//! Base16 (tinted-theming) YAML output format.
//!
//! Follows the tinted-theming Base16 scheme specification:
//! <https://github.com/tinted-theming/home/blob/main/styling.md>
//!
//! Each color is emitted as a lowercase 6-character hex string without the
//! leading `#`, matching the convention used by tinted-theming tools.

use std::io::Write;

use crate::palette::Palette;

/// Renders a palette as a tinted-theming Base16 YAML string.
///
/// # Arguments
/// - `palette` - the complete 16-slot palette
/// - `name` - scheme name (e.g. `"arpeggio"`)
/// - `author` - scheme author (e.g. `"municorn"`)
pub fn render_base16_yaml(palette: &Palette, name: &str, author: &str) -> String {
    let hex = palette.to_hex_map();

    // emit in canonical slot order
    let slots = [
        "base00", "base01", "base02", "base03", "base04", "base05", "base06", "base07", "base08",
        "base09", "base0A", "base0B", "base0C", "base0D", "base0E", "base0F",
    ];

    let mut out = String::new();

    out.push_str("system: \"base16\"\n");
    out.push_str(&format!("name: \"{name}\"\n"));
    out.push_str(&format!("author: \"{author}\"\n"));
    out.push_str("palette:\n");
    out.push('\n');

    for slot in slots {
        let Some(color) = hex.get(slot) else {
            continue;
        };

        out.push_str(&format!("  {slot}: \"{color}\"\n"));
    }

    out
}

/// Writes a Base16 YAML palette to the given writer.
pub fn write_base16_yaml(
    writer: &mut dyn Write,
    palette: &Palette,
    name: &str,
    author: &str,
) -> std::io::Result<()> {
    let yaml = render_base16_yaml(palette, name, author);
    writer.write_all(yaml.as_bytes())
}
