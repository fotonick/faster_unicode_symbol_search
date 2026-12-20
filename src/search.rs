//! Fuzzy symbol search: fzf-style scoring from `nucleo-matcher`, plus a few bonuses for this data.
//!
//! Scoring is the slow part, so skip lines that lack some letter of the query, using an index
//! computed by build.rs. See ARCHITECTURE.md for the reasoning and discarded alternatives.

use crate::index::{self, letter_mask};
use crate::symbols::Symbol;
use nucleo_matcher::{
    pattern::{CaseMatching, Normalization, Pattern},
    Config, Matcher, Utf32Str,
};
use std::cmp::Reverse;

const MAX_RESULTS: usize = 10;
const MAX_CANDIDATES: usize = 4_000;

// For scale, nucleo gives 16 points per matched character and up to about 10 more for its position.
const SYMBOL_BONUS: u32 = 10_000; // query is the symbol itself
const WHOLE_NAME_BONUS: u32 = 40; // query is the entire name or an entire alias
const WHOLE_WORD_BONUS: u32 = 20; // per query word
const EXACT_CASE_BONUS: u32 = 1; // per query word, to tell Delta from delta

static CONTENT: &str = include_str!("symbols.txt");
static INDEX: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/symbols.idx"));

/// Best matches for `query`, best first. A blank query matches everything.
pub fn search_symbols(query: &str) -> Vec<Symbol<'static>> {
    let query = query.trim();
    let words: Vec<&str> = query.split_whitespace().collect();
    let required_letters = words
        .iter()
        .filter(|word| !word.starts_with('!')) // negated
        .fold(0, |mask, word| mask | letter_mask(word));
    let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
    // A lone operator like "$" makes an empty pattern, which would match everything
    let only_symbols = pattern.atoms.is_empty() && !query.is_empty();
    let mut matcher = Matcher::new(Config::DEFAULT);
    let mut buf = Vec::new();

    let mut hits = Vec::new();
    let mut rest = CONTENT;
    for record in INDEX.as_chunks().0 {
        let (letters, line_len) = index::decode(record);
        let (line, next) = rest.split_at(line_len);
        rest = next;
        let may_match = !only_symbols && letters & required_letters == required_letters;
        if !may_match && !line.starts_with(query) {
            continue;
        }

        let symbol = Symbol::parse(line).unwrap();
        let is_symbol = symbol.symbol == query;
        let fuzzy_score = if may_match {
            pattern.score(Utf32Str::new(symbol.text, &mut buf), &mut matcher)
        } else {
            None
        };
        let score = match (fuzzy_score, is_symbol) {
            (None, false) => continue,
            (score, true) => score.unwrap_or(0) + SYMBOL_BONUS,
            (Some(score), false) => score,
        };
        // Best first: highest score, then shortest name, then file order (sorted by symbol)
        let name_len = symbol.text.find('|').unwrap_or(symbol.text.len());
        hits.push((Reverse(score), name_len, symbol));
    }

    // Bonuses are slow to compute, so if there are many hits, only consider the most promising
    if hits.len() > MAX_CANDIDATES {
        hits.select_nth_unstable(MAX_CANDIDATES);
        hits.truncate(MAX_CANDIDATES);
    }
    for (score, _, symbol) in &mut hits {
        score.0 += bonus(symbol, query, &words);
    }
    hits.sort_unstable();
    hits.truncate(MAX_RESULTS);
    hits.into_iter().map(|(_, _, symbol)| symbol).collect()
}

/// Extra points for matching the whole name, an alias, or words
fn bonus(symbol: &Symbol, query: &str, words: &[&str]) -> u32 {
    let mut bonus = 0;

    let joined = words.concat(); // because aliases are like "RightArrow"
    let mut aliases = symbol.aliases().split_whitespace();
    if symbol.name().eq_ignore_ascii_case(query)
        || aliases.any(|alias| alias.eq_ignore_ascii_case(&joined))
    {
        bonus += WHOLE_NAME_BONUS;
    }

    for word in words {
        let best_match = symbol
            .text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|token| token.eq_ignore_ascii_case(word))
            .map(|token| WHOLE_WORD_BONUS + (token == *word) as u32 * EXACT_CASE_BONUS)
            .max();
        bonus += best_match.unwrap_or(0);
    }
    bonus
}

#[cfg(test)]
mod tests {
    use super::*;

    fn symbols(query: &str) -> Vec<&'static str> {
        search_symbols(query).iter().map(|s| s.symbol).collect()
    }

    fn assert_first(query: &str, expected: &str) {
        let found = symbols(query);
        assert_eq!(
            found.first().copied(),
            Some(expected),
            "{:?} found {:?}",
            query,
            found
        );
    }

    #[test]
    fn ranks_best_match_first() {
        for (query, expected) in &[
            ("rarr", "→"),
            ("rArr", "⇒"),
            ("capital delta", "Δ"),
            ("Capital Delta", "Δ"),
            ("almost equal", "≈"),
            ("not equal", "≠"),
            ("delta", "δ"),
            ("Delta", "Δ"),
            ("micro", "µ"),
            ("lightning", "☇"),
            ("heart red", "❤️"),
            ("plusm", "±"),
            ("check mark", "✓"),
            ("x", "x"),
        ] {
            assert_first(query, expected);
        }
    }

    #[test]
    fn right_arrow_is_near_top() {
        assert!(symbols("right arrow")[..2].contains(&"→"));
    }

    #[test]
    fn both_deltas_lead() {
        assert_eq!(symbols("delta")[..2], ["δ", "Δ"]);
    }

    #[test]
    fn matches_skipped_letters() {
        assert_eq!(symbols("grk delta")[..2], ["δ", "Δ"]);
    }

    #[test]
    fn finds_symbols_themselves() {
        // Including the fuzzy matcher's operators
        for symbol in &["→", "µ", "X", "\"", "|", "\\", "$", "^", "!", "'", "#"] {
            assert_first(symbol, symbol);
        }
    }

    #[test]
    fn supports_operators() {
        let found = search_symbols("!bold capital delta");
        assert_eq!(found[0].symbol, "Δ");
        assert!(found.iter().all(|s| !s.name().contains("bold")));
    }

    #[test]
    fn no_match() {
        assert!(symbols("zzqq").is_empty());
    }

    #[test]
    fn blank_query_matches_everything() {
        assert_eq!(symbols(" ").len(), MAX_RESULTS);
    }

    #[test]
    fn index_agrees_with_content() {
        let line_lens = INDEX.as_chunks().0.iter().map(|r| index::decode(r).1);
        assert!(line_lens.eq(CONTENT.split_inclusive('\n').map(str::len)));
    }
}
