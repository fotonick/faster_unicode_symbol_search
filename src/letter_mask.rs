// Shared by build.rs (via `include!`) and the library, which must agree on the encoding.

/// Set of ASCII letters (case-insensitive) and digits occurring in `bytes`, one bit each.
/// All other characters are ignored.
pub fn letter_mask(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0, |mask, &b| match b {
        b'a'..=b'z' => mask | 1 << (b - b'a'),
        b'A'..=b'Z' => mask | 1 << (b - b'A'),
        b'0'..=b'9' => mask | 1 << (b - b'0' + 26),
        _ => mask,
    })
}
