#!/usr/bin/env python3
import json
import sys
import urllib.request

# Sources
UNICODE_DATA_URL = "https://www.unicode.org/Public/UCD/latest/ucd/UnicodeData.txt"
EMOJI_TEST_URL = "https://www.unicode.org/Public/emoji/latest/emoji-test.txt"
ENTITIES_URL = "https://html.spec.whatwg.org/entities.json"
OUTPUT_FILE = "src/symbols.txt"


def fetch(url):
    print(f"Fetching {url}...")
    req = urllib.request.Request(url, headers={"User-Agent": "fuss/0.1"})
    try:
        with urllib.request.urlopen(req) as response:
            return response.read().decode("utf-8")
    except Exception as e:
        print(f"Error: {e}")
        sys.exit(1)


def main():
    # 1. Load Unicode Data
    unicode_db = {}
    for line in fetch(UNICODE_DATA_URL).splitlines():
        if not line or line.startswith("#"):
            continue
        p = line.split(";")
        code, name, cat = p[0], p[1], p[2]
        # Exclude characters that are not useful for direct searching:
        # - Cc (Other, Control): e.g., carriage return, tab.
        # - Cs (Other, Surrogate): Half of a surrogate pair in UTF-16.
        # - Co (Other, Private Use): Custom symbols not standardized.
        # - Cn (Other, Not Assigned): Reserved for future use.
        # - M (Mark): Combining characters like accents that modify others.
        # Also exclude generic names in brackets like <control> or <not a character>.
        if (
            cat in ("Cc", "Cs", "Co", "Cn")
            or cat.startswith("M")
            or (name.startswith("<") and name.endswith(">"))
        ):
            continue
        char = chr(int(code, 16))
        unicode_db[char] = {"name": name.lower(), "aliases": set(), "keywords": set()}

    # 2. Load Emojis (including sequences)
    for line in fetch(EMOJI_TEST_URL).splitlines():
        if ";" not in line or "#" not in line:
            continue
        parts = line.split("#", 1)
        meta = parts[0].split(";", 1)
        # "fully-qualified" sequences include all necessary components (like Variation
        # Selector-16) to ensure consistent emoji rendering. We ignore "minimal-qualified"
        # and "unqualified" versions to avoid duplicate entries for the same emoji.
        if len(meta) < 2 or "fully-qualified" not in meta[1]:
            continue

        char_and_name = parts[1].strip().split(" ", 1)
        if len(char_and_name) < 2:
            continue
        char, name = char_and_name

        if char not in unicode_db:
            unicode_db[char] = {
                "name": name.lower(),
                "aliases": set(),
                "keywords": set(),
            }
        unicode_db[char]["keywords"].add("emoji")

    # 3. Load HTML Entities as aliases
    entities = json.loads(fetch(ENTITIES_URL))
    for ent, info in entities.items():
        char = info["characters"]
        if char in unicode_db:
            unicode_db[char]["aliases"].add(ent.strip("&;"))

    # 4. Write Output
    print(f"Writing to {OUTPUT_FILE}...")
    with open(OUTPUT_FILE, "w", encoding="utf-8") as f:
        for char in sorted(unicode_db.keys(), key=lambda x: (x.lower(), x)):
            item = unicode_db[char]
            line = f" {char}| {item['name']}"
            if item["aliases"]:
                line += "| " + " ".join(sorted(item["aliases"]))
            if item["keywords"]:
                line += " # " + " ".join(sorted(item["keywords"]))
            f.write(line + "\n")


if __name__ == "__main__":
    main()
