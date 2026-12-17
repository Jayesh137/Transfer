//! Pairing token: generation and constant-time comparison.

use rand::RngCore;
use subtle::ConstantTimeEq;

/// 32 random bytes from the OS RNG, as 64 lowercase hex chars.
pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// True only when `given` is exactly `expected`. Compared in constant time.
pub fn token_matches(expected: &str, given: Option<&str>) -> bool {
    match given {
        Some(g) if !expected.is_empty() && g.len() == expected.len() => {
            g.as_bytes().ct_eq(expected.as_bytes()).into()
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_token_is_64_lowercase_hex() {
        let t = generate_token();
        assert_eq!(t.len(), 64);
        assert!(t.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
    }

    #[test]
    fn two_tokens_differ() {
        assert_ne!(generate_token(), generate_token());
    }

    #[test]
    fn token_matches_exact_only() {
        let t = generate_token();
        assert!(token_matches(&t, Some(&t)));
        assert!(!token_matches(&t, Some(&generate_token())));
        assert!(!token_matches(&t, None));
        assert!(!token_matches(&t, Some("")));
        assert!(!token_matches(&t, Some(&t[..32])));
    }
}
