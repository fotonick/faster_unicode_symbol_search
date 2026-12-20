//! Precomputes an index of src/symbols.txt, so that a search can quickly skip most lines.
//!
//! It has one 6-byte little-endian record per line: u32 letter mask, u16 line length with newline.

use std::{convert::TryFrom, env, fs, path::Path};

include!("src/letter_mask.rs");

const SYMBOLS: &str = "src/symbols.txt";

fn main() {
    println!("cargo:rerun-if-changed={}", SYMBOLS);
    println!("cargo:rerun-if-changed=src/letter_mask.rs");

    let mut index = Vec::new();
    for line in fs::read_to_string(SYMBOLS).unwrap().split_inclusive('\n') {
        let delimiter = line
            .find("| ")
            .unwrap_or_else(|| panic!("{}: expected '| ' delimiter in {:?}", SYMBOLS, line));
        let text = &line[delimiter..];
        // The matcher can match "e" to "é", so never rule out lines with non-ASCII text.
        let mask = if text.is_ascii() {
            letter_mask(text)
        } else {
            u32::MAX
        };
        index.extend_from_slice(&mask.to_le_bytes());
        index.extend_from_slice(&u16::try_from(line.len()).unwrap().to_le_bytes());
    }

    let out_dir = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&out_dir).join("symbols.idx"), index).unwrap();
}
