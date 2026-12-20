//! An index of symbols.txt, so that a search can quickly skip most lines.
//!
//! build.rs encodes one record per line, and the library decodes them.

use crate::symbols::Symbol;

/// Little-endian u32 letter mask, then u16 length of the line, including its newline
pub type Record = [u8; 6];

/// Set of ASCII letters in `text`, ignoring case, one bit each. Other characters are ignored.
pub fn letter_mask(text: &str) -> u32 {
    text.bytes()
        .filter(u8::is_ascii_alphabetic)
        .fold(0, |mask, b| mask | 1 << (b.to_ascii_lowercase() - b'a'))
}

#[allow(dead_code)] // only used by build.rs
pub fn encode(line: &str) -> Option<Record> {
    let text = Symbol::parse(line)?.text;
    // The matcher can match "e" to "é", so never rule out lines with non-ASCII text
    let letters = if text.is_ascii() {
        letter_mask(text)
    } else {
        u32::MAX
    };
    let [a, b, c, d] = letters.to_le_bytes();
    let [e, f] = u16::try_from(line.len()).ok()?.to_le_bytes();
    Some([a, b, c, d, e, f])
}

/// Letter mask and line length
pub fn decode(&[a, b, c, d, e, f]: &Record) -> (u32, usize) {
    (
        u32::from_le_bytes([a, b, c, d]),
        u16::from_le_bytes([e, f]).into(),
    )
}
