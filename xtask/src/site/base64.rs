//! Base64 (RFC 4648), padded: how a page names a hash and holds a picture, and how a browser hands a picture over.

/// Its characters, its padding, the bits of each character, and the bytes and characters of a group.
const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const PAD: char = '=';
const BITS: u32 = 6;
const BYTES: usize = 3;
const CHARS: usize = 4;

/// `bytes` in Base64.
pub(super) fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(BYTES) * CHARS);
    for group in bytes.chunks(BYTES) {
        let byte = |i: usize| u32::from(group.get(i).copied().unwrap_or_default());
        let all = (byte(0) << 16) | (byte(1) << 8) | byte(2);
        for at in 0..CHARS {
            let shift = BITS * u32::try_from(CHARS - 1 - at).unwrap_or_default();
            let code = usize::try_from((all >> shift) & 0x3f).unwrap_or_default();
            out.push(if at > group.len() {
                PAD
            } else {
                char::from(DIGITS[code])
            });
        }
    }
    out
}

/// The bytes `text` stands for; `None` when it holds anything else.
pub(super) fn decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / CHARS * BYTES);
    let (mut held, mut bits) = (0_u32, 0);
    for c in text.trim_end_matches(PAD).bytes() {
        let digit = DIGITS.iter().position(|d| *d == c)?;
        held = (held << BITS) | u32::try_from(digit).ok()?;
        bits += BITS;
        if bits >= u8::BITS {
            bits -= u8::BITS;
            out.push(u8::try_from((held >> bits) & 0xff).ok()?);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_matches_the_standards_own_examples_both_ways() {
        let cases = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ];
        for (text, want) in cases {
            assert_eq!(encode(text.as_bytes()), want);
            assert_eq!(decode(want).unwrap(), text.as_bytes());
        }
        assert_eq!(encode(&[0xfb, 0xff, 0xfe]), "+//+");
        assert_eq!(decode("+//+").unwrap(), [0xfb, 0xff, 0xfe]);
        assert_eq!(decode("Zm9*"), None);
    }
}
