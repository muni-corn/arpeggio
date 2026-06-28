mod cli;
mod cluster;
mod color;
mod ingest;
mod output;
mod palette;

use std::io::{self, Write};

use ::palette::Oklch;
use clap::Parser;

use crate::{
    cli::{Opts, OutputFormat},
    cluster::run_kmeans,
    ingest::ingest_images,
    palette::{
        Base16Slot, Palette, accents::assign_accents, harmonize::harmonize_accents,
        neutrals::derive_neutrals, ramp::interpolate_ramp, synthesis::synthesize_missing,
    },
};

fn main() {
    let opts = Opts::parse();

    // --- stage 1: ingest ---
    let population = ingest_images(&opts.inputs).unwrap_or_else(|e| {
        eprintln!("error: couldn't load image(s): {e}");
        std::process::exit(1);
    });

    if population.samples.is_empty() {
        eprintln!("error: no usable pixels found in the provided image(s)");
        std::process::exit(1);
    }

    // --- stage 2: cluster ---
    let clusters = run_kmeans(&population.samples, opts.clusters, opts.seed);

    if clusters.is_empty() {
        eprintln!("error: clustering produced no results");
        std::process::exit(1);
    }

    // --- polarity resolution ---
    let polarity = opts.polarity(population.median_lightness());

    // --- stage 3: neutrals (base00 and base07) ---
    let neutrals = derive_neutrals(&clusters, polarity);

    // --- stage 4: accent assignment via Hungarian matching ---
    let mut accent_assignments = assign_accents(&clusters);

    // --- stage 5: synthesis of missing accent slots ---
    let brown = synthesize_missing(&mut accent_assignments, &clusters);

    // --- compute target chroma from found (non-synthesized) accents ---
    let found_chromas: Vec<f32> = accent_assignments
        .iter()
        .filter_map(|a| {
            a.cluster.as_ref().filter(|c| c.weight > 0.0).map(|c| {
                let oklch = c.as_oklch();
                oklch.chroma
            })
        })
        .collect();

    let target_chroma = if found_chromas.is_empty() {
        // no found accents: use a moderate default chroma
        0.08
    } else {
        let mut sorted = found_chromas.clone();
        sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
        sorted[sorted.len() / 2]
    };

    // --- stage 6: harmonize accents (APCA lift + vibrancy) ---
    let raw_accents: Vec<(Base16Slot, Oklch)> = accent_assignments
        .iter()
        .filter_map(|a| a.cluster.as_ref().map(|c| (a.slot, c.as_oklch())))
        .collect();

    let harmonized = harmonize_accents(
        &raw_accents,
        neutrals.background,
        polarity,
        opts.min_contrast,
        opts.vibrancy,
        target_chroma,
    );

    // also harmonize brown
    use crate::palette::harmonize::harmonize_accent;
    let harmonized_brown = harmonize_accent(
        brown,
        neutrals.background,
        polarity,
        opts.min_contrast,
        opts.vibrancy,
        target_chroma,
    );

    // --- stage 7: build neutral ramp (base01..base06) ---
    let ramp = interpolate_ramp(neutrals.background, neutrals.foreground, polarity);

    // --- assemble final palette ---
    let mut pal = Palette::new();

    // neutrals: endpoints
    pal.set(Base16Slot::Base00, neutrals.background);
    pal.set(Base16Slot::Base07, neutrals.foreground);

    // neutrals: ramp
    for (slot, color) in ramp {
        pal.set(slot, color);
    }

    // accents: harmonized base08..base0E
    for (slot, color) in harmonized {
        pal.set(slot, color);
    }

    // accent: brown (base0F)
    pal.set(Base16Slot::Base0F, harmonized_brown);

    // --- terminal preview (before format output so it shows even when piped) ---
    if !opts.no_preview
        && let Err(e) = output::preview::write_preview(&mut io::stderr(), &pal)
    {
        eprintln!("warning: couldn't write color preview: {e}");
    }

    // --- stage 8: output ---
    let mut writer: Box<dyn Write> = match &opts.output {
        Some(path) => {
            let f = std::fs::File::create(path).unwrap_or_else(|e| {
                eprintln!("error: couldn't create output file '{path}': {e}");
                std::process::exit(1);
            });
            Box::new(f)
        }
        None => Box::new(io::stdout()),
    };

    let result = match opts.format {
        OutputFormat::Base16 => {
            output::base16::write_base16_yaml(&mut *writer, &pal, &opts.name, &opts.author)
        }
        OutputFormat::Toml => output::toml::write_toml(&mut *writer, &pal),
    };

    if let Err(e) = result {
        eprintln!("error: couldn't write output: {e}");
        std::process::exit(1);
    }
}
