use serde::{Deserialize, Serialize};
use std::fmt;

// Use owned strings instead of references to original string for serializability
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Symbol {
    pub symbol: String,
    pub description: String,
    pub hidden_description: String,
}

#[derive(Clone, Debug)]
pub struct Symbols<'a> {
    pub content: &'a str,
}

impl<'a> Symbols<'a> {
    pub fn new(content: &'a str) -> Self {
        Self { content }
    }
}

#[derive(Debug)]
pub enum SymbolError {}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Symbol {{ symbol: &\"{}\", description: &\"{}\", hidden_description: &\"{}\" }}",
            self.symbol.escape_debug(),
            self.description.escape_debug(),
            self.hidden_description.escape_debug()
        )
    }
}

// Parsing logic moved/adapted to search or per-line parsing
pub fn parse_symbol(line: &str) -> Result<Symbol, SymbolError> {
    let delim_pos = line
        .find("| ")
        .expect(&format!("Expected '| ' delimiter in line {}", line));
    let symbol = &line[1..delim_pos];
    let description = &line.get(delim_pos + 2..).expect(&format!(
        "Expected text after '| ' delimiter in line {}",
        line
    ));
    let main_description;
    let hidden_description;
    if let Some(delim_pos) = description.find("# ") {
        main_description = description[..delim_pos].trim();
        hidden_description = description.get(delim_pos + 2..).expect(&format!(
            "Expected text after '# ' delimiter in line {}",
            line
        ));
    } else {
        main_description = description.trim();
        hidden_description = "";
    }
    Ok(Symbol {
        symbol: symbol.to_string(),
        description: main_description.to_string(),
        hidden_description: hidden_description.to_string(),
    })
}
