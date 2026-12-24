//! The URL scheme check behind `sanitize_url`.
//!
//! Proven in `proofs/Mdrs/Url.lean`: an accepted URL either has no scheme or its scheme is
//! one of `http`, `https`, `mailto` or `tel`, compared without ASCII case, after dropping the
//! bytes browsers ignore. So `javascript:`, `vbscript:` and `data:` are always rejected,
//! however they are cased or split by spaces and control characters.

/// Whether a browser drops this byte before reading a URL's scheme: ASCII controls, space and
/// DEL. Bytes of non-ASCII characters are all 0x80 or above, so they are kept.
pub fn is_dropped(byte: u8) -> bool {
    byte <= 32 || byte == 127
}

/// The URL with the dropped bytes removed.
pub fn filtered(url: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < url.len() {
        if !is_dropped(url[i]) {
            out.push(url[i]);
        }
        i += 1;
    }
    out
}

/// The index of the first `:`, or the length when there is none.
pub fn first_colon(bytes: &[u8]) -> usize {
    let mut i = 0;
    let mut found = bytes.len();
    while i < bytes.len() {
        if found == bytes.len() && bytes[i] == b':' {
            found = i;
        }
        i += 1;
    }
    found
}

pub fn is_alpha(byte: u8) -> bool {
    (b'a' <= byte && byte <= b'z') || (b'A' <= byte && byte <= b'Z')
}

pub fn is_scheme_byte(byte: u8) -> bool {
    is_alpha(byte) || (b'0' <= byte && byte <= b'9') || byte == b'+' || byte == b'.' || byte == b'-'
}

/// Whether `bytes[..end]` is a URL scheme: a letter, then letters, digits, `+`, `.` or `-`.
pub fn is_scheme(bytes: &[u8], end: usize) -> bool {
    if end == 0 || end > bytes.len() {
        return false;
    }
    let mut ok = is_alpha(bytes[0]);
    let mut i = 1;
    while i < end {
        if !is_scheme_byte(bytes[i]) {
            ok = false;
        }
        i += 1;
    }
    ok
}

pub fn to_lower(byte: u8) -> u8 {
    if b'A' <= byte && byte <= b'Z' {
        byte + 32
    } else {
        byte
    }
}

/// Whether `bytes[..end]` equals the lowercase `word`, ignoring ASCII case.
pub fn prefix_is(bytes: &[u8], end: usize, word: &[u8]) -> bool {
    if end != word.len() || end > bytes.len() {
        return false;
    }
    let mut same = true;
    let mut i = 0;
    while i < end {
        if to_lower(bytes[i]) != word[i] {
            same = false;
        }
        i += 1;
    }
    same
}

/// Whether `bytes[..end]` is an allowed scheme.
pub fn is_safe_scheme(bytes: &[u8], end: usize) -> bool {
    prefix_is(bytes, end, b"http")
        || prefix_is(bytes, end, b"https")
        || prefix_is(bytes, end, b"mailto")
        || prefix_is(bytes, end, b"tel")
}

/// Whether a URL, with its character references already decoded, may be kept: it has no
/// scheme, or an allowed one.
pub fn url_scheme_allowed(decoded: &[u8]) -> bool {
    let probe = filtered(decoded);
    let end = first_colon(&probe);
    if end == probe.len() || !is_scheme(&probe, end) {
        true
    } else {
        is_safe_scheme(&probe, end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_dangerous_schemes_however_they_are_written() {
        for url in [
            "javascript:alert(1)",
            "JaVaScRiPt:alert(1)",
            " java\tscript:x",
            "java\u{0}script:x",
            "\u{7f}vbscript:x",
            "data:text/html,x",
            "j\na\rv\u{1}ascript:x",
        ] {
            assert!(!url_scheme_allowed(url.as_bytes()), "{url:?}");
        }
    }

    #[test]
    fn accepts_safe_schemes_and_relative_urls() {
        for url in [
            "https://e.com",
            "HTTP://e.com",
            "mailto:a@b",
            "tel:+1",
            "/a:b",
            "a/b:c",
            "#x",
            "?q=a:b",
            "",
            "1abc:x",
            "café:x",
            ":x",
        ] {
            assert!(url_scheme_allowed(url.as_bytes()), "{url:?}");
        }
        assert!(!url_scheme_allowed(b"ftp://x"));
        // Spaces are dropped before the scheme is read, so this is the scheme `java`.
        assert!(!url_scheme_allowed(b"ja va:x"));
        assert!(!is_scheme(b"ab", 3));
        assert!(!prefix_is(b"ht", 4, b"http"));
    }
}
