//! Image loading, downsampling, and conversion to Oklab pixel populations.
//!
//! The ingest step reduces the input image(s) to a manageable set of Oklab
//! samples for clustering. Downsampling happens before conversion to avoid
//! doing expensive color-space math on millions of pixels.
//!
//! Alpha handling: fully transparent pixels (alpha < 0.5) are discarded.
//! Partially transparent pixels have their Oklab values included as-is;
//! transparency does not pre-multiply the color here because we care about
//! the hue and chroma of the color, not its blended appearance.

use std::path::Path;

use image::{DynamicImage, GenericImageView, ImageError, Pixel};
use palette::{IntoColor, Oklab, Srgb};

/// Maximum long-edge pixel count after downsampling.
///
/// 512 gives ~250k pixels for a 16:9 image, which is more than enough for
/// k-means with k=32. Higher values improve accuracy only marginally.
const MAX_LONG_EDGE: u32 = 512;

/// A population of Oklab color samples from one or more images.
///
/// Each entry is a single pixel sample in Oklab color space.
#[derive(Debug, Clone)]
pub struct PixelPopulation {
    pub samples: Vec<Oklab>,
}

impl PixelPopulation {
    /// Creates an empty population.
    pub fn new() -> Self {
        Self {
            samples: Vec::new(),
        }
    }

    /// Returns the population-weighted median Oklch L (lightness).
    ///
    /// Used by --auto polarity detection. Returns 0.5 if the population is
    /// empty.
    pub fn median_lightness(&self) -> f32 {
        if self.samples.is_empty() {
            return 0.5;
        }
        let mut ls: Vec<f32> = self.samples.iter().map(|c| c.l).collect();
        ls.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
        ls[ls.len() / 2]
    }
}

impl Default for PixelPopulation {
    fn default() -> Self {
        Self::new()
    }
}

/// Loads an image from disk.
///
/// Returns an error if the file cannot be read or decoded.
pub fn load_image(path: impl AsRef<Path>) -> Result<DynamicImage, ImageError> {
    image::open(path)
}

/// Downsamples an image so its long edge is at most `MAX_LONG_EDGE` pixels.
///
/// Uses Lanczos3 resampling for quality. If the image is already small
/// enough, it is returned unchanged (clone-free via `into_rgba8` ownership).
fn downsample(img: DynamicImage) -> DynamicImage {
    let (w, h) = img.dimensions();
    let long_edge = w.max(h);

    if long_edge <= MAX_LONG_EDGE {
        return img;
    }

    let scale = MAX_LONG_EDGE as f32 / long_edge as f32;
    let new_w = ((w as f32 * scale).round() as u32).max(1);
    let new_h = ((h as f32 * scale).round() as u32).max(1);

    img.resize(new_w, new_h, image::imageops::FilterType::Lanczos3)
}

/// Converts a downsampled image to Oklab samples, discarding transparent
/// pixels.
///
/// Pixel values are in sRGB (0..255 per channel) and converted to linear
/// sRGB before going into Oklab.
fn image_to_oklab_samples(img: &DynamicImage) -> Vec<Oklab> {
    img.pixels()
        .filter_map(|(_, _, pixel)| {
            let rgba = pixel.to_rgba();
            let [r, g, b, a] = rgba.0;

            // discard fully (or near-fully) transparent pixels
            if a < 128 {
                return None;
            }

            let srgb = Srgb::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
            let oklab: Oklab = srgb.into_color();
            Some(oklab)
        })
        .collect()
}

/// Loads, downsamples, and converts a single image to Oklab samples.
pub fn ingest_image(path: impl AsRef<Path>) -> Result<Vec<Oklab>, ImageError> {
    let img = load_image(path)?;
    let small = downsample(img);
    Ok(image_to_oklab_samples(&small))
}

/// Loads, downsamples, and converts multiple images into a single Oklab
/// population. Pixels from all images are pooled together.
pub fn ingest_images(paths: &[impl AsRef<Path>]) -> Result<PixelPopulation, ImageError> {
    let mut samples = Vec::new();

    for path in paths {
        let mut img_samples = ingest_image(path)?;
        samples.append(&mut img_samples);
    }

    Ok(PixelPopulation { samples })
}
