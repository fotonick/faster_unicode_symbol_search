//! Precomputes an index of src/symbols.txt, so that a search can quickly skip most lines.
//!
//! It has one 16-byte little-endian record per line:
//! u64 letter mask, u32 line start, u16 text offset within line, u16 line length

use std::{convert::TryFrom, env, fs, path::Path};

include!("src/letter_mask.rs");

const SYMBOLS: &str = "src/symbols.txt";

fn main() {
    println!("cargo:rerun-if-changed={}", SYMBOLS);
    println!("cargo:rerun-if-changed=src/letter_mask.rs");

    let content = fs::read_to_string(SYMBOLS).unwrap();
    let mut index = Vec::new();
    let mut start = 0;
    for (i, raw_line) in content.split_inclusive('\n').enumerate() {
        let line = raw_line.trim_end_matches('\n');
        let text_offset = line
            .find("| ")
            .unwrap_or_else(|| panic!("{}:{}: expected '| ' delimiter", SYMBOLS, i + 1))
            + 2;
        let text = &line[text_offset..];
        // The matcher can match "e" to "é", so never rule out lines with non-ASCII text.
        let mask = if text.is_ascii() {
            letter_mask(text.as_bytes())
        } else {
            u64::MAX
        };
        index.extend_from_slice(&mask.to_le_bytes());
        index.extend_from_slice(&u32::try_from(start).unwrap().to_le_bytes());
        index.extend_from_slice(&u16::try_from(text_offset).unwrap().to_le_bytes());
        index.extend_from_slice(&u16::try_from(line.len()).unwrap().to_le_bytes());
        start += raw_line.len();
    }

    let out_dir = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&out_dir).join("symbols.idx"), index).unwrap();
}
