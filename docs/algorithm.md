# Arpeggio algorithm overview

Arpeggio generates base16 color schemes from images using a pipeline of
perceptually grounded steps. This document explains each stage and the
reasoning behind its design.

## Color space

All internal work uses **Oklch** (and its Cartesian cousin Oklab) as the
primary color space. Oklch was chosen over CIELAB, HSV, or HCT because:

- **Perceptual uniformity**: equal Euclidean distances in Oklab correspond to
  roughly equal perceived color differences, making clustering and interpolation
  behave as expected.
- **Hue linearity**: Oklch hue is stable across lightness changes, unlike
  CIELAB's hue shifts at high chroma. This is the key property that prevents
  the red↔green swap seen in naive generators — a dark warm red stays red
  regardless of its L/C values.
- **Rust ecosystem**: `palette 0.7` has first-class Oklab/Oklch support with
  all needed conversions.

**Contrast** is measured separately using **APCA-W3** (Advanced Perceptual
Contrast Algorithm), which is more accurate than WCAG 2.x for dark-mode
interfaces.

## Pipeline stages

### 1. Ingest

Images are loaded and downsampled so the long edge is at most 512 pixels,
using Lanczos3 filtering. Transparent pixels (alpha < 128) are discarded.
Pixels are converted from sRGB to Oklab for clustering.

Downsampling happens before color-space conversion for efficiency: a 8890×5000
image becomes ~512×288 (~150k pixels vs 44M).

### 2. Cluster

**Weighted k-means in Oklab** (k=32 by default, 3 runs with consecutive seeds,
best run selected by convergence score) extracts dominant colors.

The `kmeans_colors` crate provides the algorithm. A `Calculate` implementation
for Oklab is provided via the `OklabSample` newtype (required to satisfy Rust's
orphan rule for foreign trait + foreign type).

Results are `Cluster`s with a centroid and population weight. Sorted by
descending weight so the most dominant colors come first.

### 3. Polarity

The scheme polarity (dark or light background) is resolved from flags:

- `--light`: always light mode.
- `--auto`: detect from the population-weighted median Oklch L of the image.
  Median L > 0.5 → light mode.
- Default: dark mode.

### 4. Neutrals (base00, base07)

**Background (base00)** is derived from the cluster closest to the target
lightness (L=0.18 for dark mode), blending 70% toward the target to preserve
image character. Chroma is capped at 0.035 for a neutral feel with a subtle
image hue tint.

**Foreground (base07)** is similarly derived then contrast-lifted in 0.01
Oklch L steps until APCA |Lc| ≥ 75 against the background.

This gives both neutrals a subtle tint from the image's dominant hue rather
than pure black/white, making the scheme feel cohesive.

### 5. Accent assignment (the anti-swap core)

The 7 hue-assigned accent slots (base08..base0E) are populated via the
**Hungarian algorithm** applied to a cost matrix where:

- **Rows** = colorful clusters (chroma ≥ 0.04).
- **Columns** = 7 accent slots with calibrated Oklch hue anchors.
- **Cost** = normalized circular hue distance from cluster hue to anchor hue.

Calibrated Oklch hue anchors (empirically derived from sRGB primaries):

| Slot   | Color  | Anchor hue | Half-width |
| ------ | ------ | ---------- | ---------- |
| base08 | red    | 29°        | ±18°       |
| base09 | orange | 52°        | ±22°       |
| base0A | yellow | 105°       | ±28°       |
| base0B | green  | 135°       | ±32°       |
| base0C | aqua   | 195°       | ±25°       |
| base0D | blue   | 265°       | ±30°       |
| base0E | purple | 305°       | ±40°       |

Using **hue distance as the primary cost** (not full ΔE) means a dark warm red
is correctly assigned to red even if its L/chroma distance to the green anchor
is shorter in Lab. This prevents red↔green swaps.

The global Hungarian optimum prevents two clusters from competing for the same
slot, which greedy nearest-neighbor matching allows.

Assignments with cost > 0.9 (i.e. hue is more than 90% of the half-width away)
are rejected; the slot is left empty for synthesis.

### 6. Synthesis (no garish defaults)

Empty slots are filled by **synthesis from image accent statistics**:

1. Compute the median L and chroma of the image's directly assigned accents.
2. For each empty slot: construct a color at the canonical Oklch hue using the
   image's median L and 1.2× median chroma (a modest boost for legibility).
3. Gamut-map the result.

For `you_and_me.png` this is rarely needed (rich color variety). For
`yellowstone.png` (muted, limited hue variety) almost every slot is
synthesized — but the result uses Yellowstone's own earthy lightness and chroma,
producing muted sage greens and slate blues rather than garish `#00ff00`.

**Brown (base0F)** is always synthesized:

1. Prefer a cluster near the brown hue (~55°) with low L.
2. Fall back to the orange slot (base09) darkened to L≤0.50.
3. Last resort: image accent stats at brown hue.

### 7. Harmonize

For each accent:

1. **Gamut map** via chroma reduction (preserves hue and L, reduces C until
   in-gamut).
2. **Vibrancy scaling**: blend chroma between the color's own and the image
   median, controlled by `--vibrancy` (default 0.75). Lower vibrancy for muted
   images keeps accents naturalistic.
3. **APCA contrast lift**: step L in 0.01 increments until APCA |Lc| ≥
   `--min-contrast` (default 45) against the background.

### 8. Ramp (base01..base06)

Six intermediate neutrals are interpolated **linearly in Oklab** between base00
and base07. Linear Oklab interpolation is perceptually smooth with no hue
shifts or brightness jumps.

**Base03 contrast guard**: base03 is the comment color. If the interpolated L
produces APCA |Lc| < 30 against the background, L is lifted until it meets the
threshold. 30 is intentionally relaxed (versus 45 for accents) because comments
are intentionally de-emphasized.

### 9. Output

- **Base16 YAML**: tinted-theming format with `system`, `name`, `author`,
  and `base00`..`base0F` hex values.
- **TOML**: flat key-value hex map.

Colors are converted from Oklch to sRGB at output time; a final safety-net
clamp handles any residual out-of-gamut values.

## Known limitations and future work

- **k-means is non-deterministic** by nature; results are seeded (default
  seed=42) for reproducibility. Different seeds can produce slightly different
  results for ambiguous images.
- **Base24** support (bright accent variants) is the planned next step. The
  bright variants would be derived as L and chroma shifts of the base16 accents.
- **Light mode** is implemented but less tested than dark mode. The APCA
  direction is correct but the synthesis and harmonization may need tuning for
  very light images.
- **Multi-image input** pools pixels from all images. This is intentional for
  wallpaper slideshows but may produce unexpected results for images with very
  different color profiles.
