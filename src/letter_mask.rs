// Shared by build.rs (via `include!`) and the library, which must agree on the encoding.

/// Set of ASCII letters in `text`, ignoring case, one bit each. Other characters are ignored.
pub fn letter_mask(text: &str) -> u32 {
    text.bytes()
        .filter(u8::is_ascii_alphabetic)
        .fold(0, |mask, b| mask | 1 << (b.to_ascii_lowercase() - b'a'))
}
