//! Computes the index of src/symbols.txt. See src/index.rs.

use std::{env, fs, path::Path};

// The library uses the parts that we don't
#[allow(dead_code)]
#[path = "src/index.rs"]
mod index;
#[allow(dead_code)]
#[path = "src/symbols.rs"]
mod symbols;

fn main() {
    for path in ["src/symbols.txt", "src/index.rs", "src/symbols.rs"] {
        println!("cargo:rerun-if-changed={path}");
    }

    let index: Vec<u8> = fs::read_to_string("src/symbols.txt")
        .unwrap()
        .split_inclusive('\n')
        .flat_map(|line| index::encode(line).unwrap_or_else(|| panic!("Invalid line: {line:?}")))
        .collect();
    let out_dir = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&out_dir).join("symbols.idx"), index).unwrap();
}
