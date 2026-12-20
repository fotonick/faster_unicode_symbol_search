//! Output for Alfred's script filters.

use crate::symbols::Symbol;
use serde_json::{json, Value};

/// Render `symbols` as Alfred's script filter JSON.
/// See https://www.alfredapp.com/help/workflows/inputs/script-filter/json/
pub fn render(symbols: &[Symbol]) -> String {
    let items: Vec<Value> = symbols
        .iter()
        .map(|s| json!({"arg": s.symbol, "title": s.symbol, "subtitle": subtitle(s)}))
        .collect();
    json!({ "items": items }).to_string()
}

/// "name (alias, alias)"
fn subtitle(symbol: &Symbol) -> String {
    let aliases: Vec<&str> = symbol.aliases().collect();
    if aliases.is_empty() {
        symbol.name().to_string()
    } else {
        format!("{} ({})", symbol.name(), aliases.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_escapes() {
        let symbol = Symbol {
            symbol: "\"",
            text: "quotation mark| QUOT, quot",
        };
        assert_eq!(
            render(&[symbol]),
            r#"{"items":[{"arg":"\"","subtitle":"quotation mark (QUOT, quot)","title":"\""}]}"#
        );
    }

    #[test]
    fn renders_no_results() {
        assert_eq!(render(&[]), r#"{"items":[]}"#);
    }
}
