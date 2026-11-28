//! JSON number scanner shared by the build script and the runtime data store.
//!
//! The build script and [`super::install`] must agree on which token a slot
//! refers to, so both walk the files with this one scanner. It is not a full
//! JSON parser: it finds number tokens and object keys, and skips strings
//! (including escapes) so digits inside them are never taken for numbers.

use sha2::{Digest, Sha256};

/// One number token of a JSON document.
#[derive(Debug, Clone, Copy)]
pub struct NumberToken<'a> {
    /// The token text exactly as written.
    pub text: &'a str,
    /// The raw text of the last object key read before the token. Numbers in
    /// an array carry the key of the array.
    pub key: &'a str,
}

/// The number tokens of a document in document order, and its digest.
pub struct Scan<'a> {
    /// Number tokens in document order.
    pub numbers: Vec<NumberToken<'a>>,
    /// SHA-256 of the document with every whitespace byte outside strings
    /// removed, so a reformatted copy of the same data has the same digest.
    pub digest: [u8; 32],
}

const fn is_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}

const fn is_number_byte(byte: u8) -> bool {
    matches!(byte, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
}

/// Scans `src` for number tokens and computes its digest.
///
/// # Errors
/// Returns an error for an unterminated string.
pub fn scan(src: &str) -> Result<Scan<'_>, String> {
    let bytes = src.as_bytes();
    let mut hasher = Sha256::new();
    let mut numbers = Vec::new();
    let mut key = "";
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if is_whitespace(byte) {
            i += 1;
        } else if byte == b'"' {
            let start = i;
            i += 1;
            loop {
                match bytes.get(i) {
                    None => return Err(format!("unterminated string at byte {start}")),
                    Some(b'\\') => i += 2,
                    Some(b'"') => break,
                    Some(_) => i += 1,
                }
            }
            i += 1;
            hasher.update(&bytes[start..i]);
            let mut next = i;
            while next < bytes.len() && is_whitespace(bytes[next]) {
                next += 1;
            }
            if bytes.get(next) == Some(&b':') {
                key = &src[start + 1..i - 1];
            }
        } else if byte == b'-' || byte.is_ascii_digit() {
            let start = i;
            while i < bytes.len() && is_number_byte(bytes[i]) {
                i += 1;
            }
            hasher.update(&bytes[start..i]);
            // Whitespace is not hashed, so mark where the token ends: `[1 2]`
            // and `[12]` must not share a digest.
            hasher.update([b'#']);
            numbers.push(NumberToken {
                text: &src[start..i],
                key,
            });
        } else {
            hasher.update([byte]);
            i += 1;
        }
    }
    let mut digest = [0; 32];
    digest.copy_from_slice(&hasher.finalize());
    Ok(Scan { numbers, digest })
}
