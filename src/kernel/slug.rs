//! The last step of a heading slug, before it becomes an `id` attribute.
//!
//! Proven in `proofs/Mdrs/Slug.lean`: the output holds only ASCII `a`-`z`, `0`-`9`, `-` and `_`,
//! and bytes of non-ASCII characters, so it can never close or break out of `id="..."`, whatever
//! the Unicode lowercasing and character classes before it produce. Only ASCII bytes are dropped,
//! and those never occur inside a multi-byte UTF-8 sequence, so valid UTF-8 stays valid.

/// Whether a byte may stay in an id.
pub fn is_id_byte(byte: u8) -> bool {
    (b'a' <= byte && byte <= b'z')
        || (b'0' <= byte && byte <= b'9')
        || byte == b'-'
        || byte == b'_'
        || byte >= 0x80
}

/// The slug with every other byte removed.
pub fn id_bytes(slug: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < slug.len() {
        if is_id_byte(slug[i]) {
            out.push(slug[i]);
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_id_bytes() {
        assert_eq!(
            id_bytes("a-b_9 café\"<>&'=`\t\u{7f}Z".as_bytes()),
            "a-b_9café".as_bytes()
        );
        assert_eq!(id_bytes(b""), b"");
    }
}
