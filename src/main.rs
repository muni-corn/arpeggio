// allow dead code during scaffolding; removed when all modules are wired
#![allow(dead_code)]

mod cli;
mod cluster;
mod color;
mod ingest;
mod output;
mod palette;

use palette::{Base16Slot, Palette};

fn main() {
    // reference types so they are considered used during scaffolding
    let _: Option<Palette> = None;
    let _: Option<Base16Slot> = None;
    println!("arpeggio");
}
