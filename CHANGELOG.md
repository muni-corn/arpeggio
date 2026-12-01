# Changelog

## **v0.0.2**

### Features

- **preview:** add ANSI true-color swatch preview to stderr
- wire full pipeline in main
- **output:** add Base16 YAML and TOML hex map output formats
- **ramp:** interpolate base01-base06 in Oklab with base03 contrast guard
- **harmonize:** apply APCA lift and vibrancy scaling to accents
- **synthesis:** fill missing accents from image accent statistics
- **accents:** assign clusters to hue slots via Hungarian algorithm
- **neutrals:** derive base00 and base07 from image clusters
- **cluster:** implement Calculate for Oklab and k-means wrapper
- **ingest:** load and downsample images to Oklab population
- **cli:** add ArpeggioOpts with polarity and tuning flags
- **gamut:** add chroma-reduction sRGB gamut map
- **contrast:** add APCA-W3 contrast model
- **anchors:** add calibrated Oklch hue anchors for accent slots
- **palette:** add Base16Slot enum and Palette type

### Bug fixes

- **output:** correct base16 YAML palette indentation

### Performance

- use total_cmp instead of partial_cmp for chroma sorting

### Tests

- add property tests for color pipeline modules

### Build system

- replace crate2nix with crane for rust builds
- **deps:** upgrade palette 0.7, image 0.25, clap 4; add kmeans_colors
- update rust edition to 2024
- migrate from naersk to devenv with crate2nix

### Documentation

- add algorithm overview and Oklch anchor calibration notes

---

## **v0.0.1**

---
