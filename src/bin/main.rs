#![forbid(unsafe_code)]

use faster_unicode_symbol_search::{alfred, search::search_symbols};
use std::env;
use std::process::exit;

fn main() {
    let query = env::args().skip(1).collect::<Vec<_>>().join(" ");
    if query.is_empty() || query == "-h" || query == "--help" {
        println!("Usage: {} [query]", env::args().nth(0).unwrap());
        exit(2);
    }

    println!("{}", alfred::render(&search_symbols(&query)));
}
