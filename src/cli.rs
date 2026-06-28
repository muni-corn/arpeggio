//! Command-line interface options for arpeggio.

use clap::Parser;

/// Output format for the generated palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum OutputFormat {
    /// Base16 (tinted-theming) YAML format.
    Base16,

    /// Raw hex map as TOML.
    Toml,
}

/// Polarity mode: determines whether the palette has a dark or light
/// background.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Polarity {
    /// Dark background, light foreground (default).
    Dark,

    /// Light background, dark foreground.
    Light,
}

/// arpeggio — generate base16 color schemes from images.
#[derive(Parser, Debug)]
#[command(author, version, about)]
pub struct Opts {
    /// One or more input image paths (PNG, JPEG, WebP).
    ///
    /// When multiple images are provided, pixels from all images contribute
    /// to the clustering step, weighted equally.
    #[arg(required = true)]
    pub inputs: Vec<String>,

    /// Output file path.
    ///
    /// If omitted, writes to stdout.
    #[arg(short, long)]
    pub output: Option<String>,

    /// Output format.
    #[arg(short = 'f', long, default_value = "base16")]
    pub format: OutputFormat,

    /// Scheme name embedded in Base16 YAML output.
    #[arg(short = 'n', long, default_value = "arpeggio")]
    pub name: String,

    /// Scheme author embedded in Base16 YAML output.
    #[arg(short = 'a', long, default_value = "arpeggio")]
    pub author: String,

    /// Generate a light-background scheme (dark text on light background).
    ///
    /// Mutually exclusive with --auto.
    #[arg(long, conflicts_with = "auto_polarity")]
    pub light: bool,

    /// Auto-detect polarity from the image's dominant lightness.
    ///
    /// Generates a dark scheme for dark images and a light scheme for light
    /// images. Mutually exclusive with --light.
    #[arg(long = "auto", conflicts_with = "light")]
    pub auto_polarity: bool,

    /// Number of clusters for k-means (default: 32).
    ///
    /// Higher values give finer color discrimination at the cost of speed.
    /// For most images, 24-48 is sufficient.
    #[arg(short = 'k', long, default_value_t = 32)]
    pub clusters: usize,

    /// Vibrancy factor in [0.0, 1.0] (default: 0.75).
    ///
    /// Controls how saturated accent colors are. 1.0 keeps the image's
    /// natural chroma; 0.0 produces a fully desaturated (grayscale) palette.
    /// For muted images like landscapes, lower values (0.5-0.7) work well.
    /// For vivid images, 0.75-1.0 is typical.
    #[arg(long, default_value_t = 0.75)]
    pub vibrancy: f32,

    /// Minimum APCA contrast for accent colors (default: 45.0).
    ///
    /// Accent colors are lifted in Oklch lightness until they meet this
    /// threshold against the background. Higher values increase readability
    /// at the cost of color authenticity.
    #[arg(long, default_value_t = 45.0)]
    pub min_contrast: f32,

    /// Random seed for k-means initialization (default: 42).
    ///
    /// Set to a fixed value for deterministic output. Different seeds may
    /// produce slightly different results for ambiguous images.
    #[arg(long, default_value_t = 42)]
    pub seed: u64,

    /// Suppress the terminal color preview printed to stderr.
    ///
    /// By default, arpeggio prints a two-row ANSI true-color swatch grid to
    /// stderr after generating the palette. Pass this flag to disable it,
    /// for example when running in a script or non-color terminal.
    #[arg(long)]
    pub no_preview: bool,
}

impl Opts {
    /// Returns the resolved polarity based on flags and (optionally) image
    /// stats.
    ///
    /// When `--auto` is set, `median_l` should be the population-weighted
    /// median Oklch L of the image clusters. When `--light` is set, always
    /// returns `Polarity::Light`. Otherwise, `Polarity::Dark`.
    pub fn polarity(&self, median_l: f32) -> Polarity {
        if self.light {
            Polarity::Light
        } else if self.auto_polarity {
            // images with median L > 0.5 are considered predominantly light
            if median_l > 0.5 {
                Polarity::Light
            } else {
                Polarity::Dark
            }
        } else {
            Polarity::Dark
        }
    }
}
