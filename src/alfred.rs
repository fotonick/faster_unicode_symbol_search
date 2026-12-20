//! Output for Alfred's script filters.

use crate::symbols::Symbol;
use serde_json::{json, Value};

/// Render `symbols` as Alfred's script filter JSON.
/// See https://www.alfredapp.com/help/workflows/inputs/script-filter/json/
pub fn render(symbols: &[Symbol]) -> String {
    let items: Vec<Value> = symbols
        .iter()
        .map(|s| json!({"arg": s.symbol, "title": s.symbol, "subtitle": s.description}))
        .collect();
    json!({ "items": items }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_escapes() {
        let symbol = Symbol {
            symbol: "\"".to_string(),
            description: "quotation mark".to_string(),
            hidden_description: String::new(),
        };
        assert_eq!(
            render(&[symbol]),
            r#"{"items":[{"arg":"\"","subtitle":"quotation mark","title":"\""}]}"#
        );
    }

    #[test]
    fn renders_no_results() {
        assert_eq!(render(&[]), r#"{"items":[]}"#);
    }
}
