use crate::symbols::{parse_symbol, Symbol, Symbols};
use bstr::{ByteSlice, Finder};

impl<'a> Symbols<'a> {
    pub fn search_symbols(&self, query_text: &str) -> Vec<Symbol> {
        let words: Vec<&str> = query_text.split_whitespace().collect();
        if words.is_empty() {
            return self
                .content
                .lines()
                .take(10)
                .map(|line| parse_symbol(line).unwrap())
                .collect();
        }

        // Find longest word to minimize false positives
        let anchor = words.iter().max_by_key(|w| w.len()).unwrap();

        let match_fn = create_query(query_text);
        let bytes = self.content.as_bytes();

        let mut results = Vec::new();
        let mut last_line_start = None;
        let mut count = 0;

        for idx in bytes.find_iter(anchor) {
            // Find start of line
            // Search backwards for \n from idx
            let start = bytes[..idx].rfind_byte(b'\n').map(|i| i + 1).unwrap_or(0);

            // Deduplication: if we are still in the same line as last match, skip
            if let Some(last) = last_line_start {
                if start == last {
                    continue;
                }
            }
            last_line_start = Some(start);

            // Find end of line
            let end = bytes[idx..]
                .find_byte(b'\n')
                .map(|i| idx + i)
                .unwrap_or(bytes.len());

            let line = &self.content[start..end];
            if match_fn(line) {
                match crate::symbols::parse_symbol(line) {
                    Ok(sym) => {
                        results.push(sym);
                        count += 1;
                        if count >= 10 {
                            break;
                        }
                    }
                    Err(_) => continue,
                }
            }
        }
        results
    }
}

//
// The search heuristics below match the behavior of the inspirational
// Github repo bevesce/unicode_symbols_search.
//

fn create_query<'a>(query_text: &'a str) -> Box<dyn Fn(&str) -> bool + 'a + Send + Sync> {
    let letters: Vec<&str> = query_text.split(" ").filter(|w| w.len() == 1).collect();
    if letters.len() == 1 {
        create_single_letter_query(letters[0], query_text)
    } else {
        create_words_query(query_text)
    }
}

fn create_words_query<'a>(query_text: &'a str) -> Box<dyn Fn(&str) -> bool + 'a + Send + Sync> {
    let finders: Box<Vec<Finder>> = Box::new(query_text.split(" ").map(Finder::new).collect()); // Want to reuse these structs across many closure invocations.
    let is_symbol_matching = move |line: &str| {
        let delim_pos = match line.find("| ") {
            Some(p) => p,
            None => return false,
        };
        let symbol_str = &line[1..delim_pos];
        let description_part = &line[delim_pos + 2..];

        // symbol in query...
        query_text.split(" ").any(|w| w == symbol_str) ||
        // ... or all query words found somewhere in extended description
        finders.iter().all(|f| f.find(description_part).is_some())
    };
    Box::new(is_symbol_matching)
}

fn create_single_letter_query(
    letter: &str,
    query_text: &str,
) -> Box<dyn Fn(&str) -> bool + Send + Sync> {
    let letter = letter.to_owned();
    let query = query_text.to_owned();
    let is_symbol_matching = move |line: &str| {
        let delim_pos = match line.find("| ") {
            Some(p) => p,
            None => return false,
        };
        let symbol_str = &line[1..delim_pos];
        let description_part = &line[delim_pos + 2..];

        let words_query = create_words_query(&query);
        let infix = format!(" {} ", letter);

        let main_desc = match description_part.find("# ") {
            Some(p) => &description_part[..p],
            None => description_part,
        };
        let main_desc = main_desc.trim();

        (symbol_str == letter
            || main_desc.starts_with(&infix[1..])
            || main_desc.ends_with(&infix[..infix.len() - 1])
            || main_desc.contains(&infix))
            && words_query(line)
    };
    Box::new(is_symbol_matching)
}

#[cfg(test)]
mod tests {
    use crate::symbols::Symbols;

    #[test]
    fn test_search_symbols() {
        // Test "rarr" (should not match if not present, but let's test description match)
        // Wait, "rarr" is not in the description I provided. Let's add it.
        let content = " →| rightwards arrow # rarr\n Δ| greek capital letter delta\n µ| micro sign";
        let symbols = Symbols::new(content);

        let results = symbols.search_symbols("rarr");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].symbol, "→");

        let results = symbols.search_symbols("delta");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].symbol, "Δ");

        let results = symbols.search_symbols("nonexistent");
        assert!(results.is_empty());
    }
}
