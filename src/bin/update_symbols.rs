#![forbid(unsafe_code)]

use reqwest::blocking::Client;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::process;

const UNICODE_DATA_URL: &str = "https://www.unicode.org/Public/UCD/latest/ucd/UnicodeData.txt";
const EMOJI_TEST_URL: &str = "https://www.unicode.org/Public/emoji/latest/emoji-test.txt";
const ENTITIES_URL: &str = "https://html.spec.whatwg.org/entities.json";
const OUTPUT_FILE: &str = "src/symbols.txt";
const DATA_DIR: &str = "data";

fn fetch_or_cache(
    client: &Client,
    url: &str,
    filename: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let cache_path = Path::new(DATA_DIR).join(filename);

    if cache_path.exists() {
        println!("Loading {} from cache...", filename);
        return Ok(std::fs::read_to_string(&cache_path)?);
    }

    println!("Fetching {}...", url);
    let response = client.get(url).header("User-Agent", "fuss/0.1").send()?;
    let text = response.text()?;

    std::fs::write(&cache_path, &text)?;
    println!("Cached to {}", cache_path.display());

    Ok(text)
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(DATA_DIR)?;

    let client = Client::new();

    // 1. Load Unicode Data
    let mut unicode_db: BTreeMap<String, SymbolEntry> = BTreeMap::new();

    let unicode_data = fetch_or_cache(&client, UNICODE_DATA_URL, "UnicodeData.txt")?;
    for line in unicode_data.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split(';').collect();
        if parts.len() < 3 {
            continue;
        }

        let code = parts[0];
        let name = parts[1];
        let cat = parts[2];

        // Exclude characters that are not useful for direct searching:
        // - Cc (Other, Control): e.g., carriage return, tab.
        // - Cs (Other, Surrogate): Half of a surrogate pair in UTF-16.
        // - Co (Other, Private Use): Custom symbols not standardized.
        // - Cn (Other, Not Assigned): Reserved for future use.
        // - M* (Mark): Combining characters like accents that modify others.
        // Also exclude generic names in brackets like <control> or <not a character>.
        if cat == "Cc"
            || cat == "Cs"
            || cat == "Co"
            || cat == "Cn"
            || cat.starts_with('M')
            || (name.starts_with('<') && name.ends_with('>'))
        {
            continue;
        }

        let code_point = u32::from_str_radix(code, 16)?;
        if let Some(ch) = char::from_u32(code_point) {
            let symbol = ch.to_string();
            unicode_db.insert(
                symbol,
                SymbolEntry {
                    name: name.to_lowercase(),
                    aliases: Vec::new(),
                    keywords: Vec::new(),
                },
            );
        }
    }

    // 2. Load Emojis (including sequences)
    let emoji_data = fetch_or_cache(&client, EMOJI_TEST_URL, "emoji-test.txt")?;
    for line in emoji_data.lines() {
        if !line.contains(';') || !line.contains('#') {
            continue;
        }

        let parts: Vec<&str> = line.split('#').collect();
        if parts.len() < 2 {
            continue;
        }

        let meta: Vec<&str> = parts[0].split(';').collect();
        if meta.len() < 2 {
            continue;
        }

        // "fully-qualified" sequences include all necessary components (like Variation
        // Selector-16) to ensure consistent emoji rendering. We ignore "minimal-qualified"
        // and "unqualified" versions to avoid duplicate entries for the same emoji.
        if !meta[1].trim().contains("fully-qualified") {
            continue;
        }

        let emoji_part = parts[1].trim();
        let mut parts_iter = emoji_part.split(' ');
        let char_str = match parts_iter.next() {
            Some(s) => s,
            None => continue,
        };
        // Skip the version marker (e.g., "E1.0") and take the rest as the name
        if parts_iter.next().is_none() {
            continue; // No version marker found
        }
        let name = parts_iter.collect::<Vec<_>>().join(" ");

        if unicode_db.get(char_str).is_none() {
            unicode_db.insert(
                char_str.to_string(),
                SymbolEntry {
                    name: name.to_lowercase(),
                    aliases: Vec::new(),
                    keywords: vec!["emoji".to_string()],
                },
            );
        } else {
            // Add emoji keyword to existing entry
            if let Some(entry) = unicode_db.get_mut(char_str) {
                if !entry.keywords.contains(&"emoji".to_string()) {
                    entry.keywords.push("emoji".to_string());
                }
            }
        }
    }

    // 3. Load HTML Entities as aliases
    let entities_data = fetch_or_cache(&client, ENTITIES_URL, "entities.json")?;
    let entities: Value = serde_json::from_str(&entities_data)?;

    if let Some(entities_obj) = entities.as_object() {
        for (ent, info) in entities_obj {
            if let Some(characters) = info.get("characters").and_then(|v| v.as_str()) {
                // Use the first character of the entity as the key
                if let Some(ch) = characters.chars().next() {
                    let symbol = ch.to_string();
                    if let Some(entry) = unicode_db.get_mut(&symbol) {
                        let alias = ent
                            .strip_prefix('&')
                            .unwrap_or(&ent)
                            .strip_suffix(';')
                            .unwrap_or(&ent)
                            .to_string();
                        if !entry.aliases.contains(&alias) {
                            entry.aliases.push(alias);
                        }
                    }
                }
            }
        }
    }

    // 4. Write Output
    println!("Writing to {}...", OUTPUT_FILE);
    let mut file = File::create(OUTPUT_FILE)?;

    for (symbol, entry) in &unicode_db {
        let mut line = format!(" {}| {}", symbol, entry.name);

        if !entry.aliases.is_empty() {
            let aliases_str = entry.aliases.join(" ");
            line.push_str(&format!("| {}", aliases_str));
        }

        if !entry.keywords.is_empty() {
            let keywords_str = entry.keywords.join(" ");
            line.push_str(&format!(" # {}", keywords_str));
        }

        writeln!(file, "{}", line)?;
    }

    println!(
        "Successfully generated {} with {} symbols",
        OUTPUT_FILE,
        unicode_db.len()
    );
    Ok(())
}

#[derive(Clone, Debug, Default)]
struct SymbolEntry {
    name: String,
    aliases: Vec<String>,
    keywords: Vec<String>,
}
