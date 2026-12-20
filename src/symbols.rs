//! The format of symbols.txt, which has one symbol per line, sorted by symbol:
//!
//! `symbol| name| alias alias # emoji`
//!
//! Aliases and the emoji marker are optional.

/// A line of symbols.txt
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Symbol<'a> {
    pub symbol: &'a str,
    /// Everything after the symbol, i.e. what to search
    pub text: &'a str,
}

impl<'a> Symbol<'a> {
    pub fn parse(line: &'a str) -> Option<Self> {
        let (symbol, text) = line.trim_end().split_once("| ")?;
        Some(Self { symbol, text })
    }

    pub fn name(&self) -> &'a str {
        self.name_and_aliases().0
    }

    pub fn aliases(&self) -> &'a str {
        self.name_and_aliases().1
    }

    fn name_and_aliases(&self) -> (&'a str, &'a str) {
        let described = self.text.strip_suffix(" # emoji").unwrap_or(self.text);
        described.split_once("| ").unwrap_or((described, ""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lines() {
        for (line, symbol, name, aliases) in [
            ("ƍ| turned delta\n", "ƍ", "turned delta", ""),
            ("→| arrow| rarr srarr", "→", "arrow", "rarr srarr"),
            ("❤️| red heart| heart # emoji", "❤️", "red heart", "heart"),
            // The symbol or name can contain our delimiters
            ("|| vertical line| vert", "|", "vertical line", "vert"),
            ("#️⃣| keycap: # # emoji", "#️⃣", "keycap: #", ""),
        ] {
            let parsed = Symbol::parse(line).unwrap();
            assert_eq!(
                (parsed.symbol, parsed.name(), parsed.aliases()),
                (symbol, name, aliases)
            );
        }
        assert_eq!(Symbol::parse("no delimiter"), None);
    }
}
