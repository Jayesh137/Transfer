//! Persistent app config: laptop name, slug, pairing token, port.

use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DEFAULT_PORT: u16 = 8765;
const FILE_NAME: &str = "config.json";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    pub name: String,
    pub slug: String,
    pub token: String,
    pub port: u16,
}

/// Lowercase ASCII slug for mDNS names: "Jay's ThinkPad X1" -> "jays-thinkpad-x1".
pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().filter(|c| *c != '\'' && *c != '’') {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() { "laptop".into() } else { trimmed.into() }
}

/// Reads `<dir>/config.json`, or creates it (with a fresh token) if missing or unreadable.
pub fn load_or_create(dir: &Path, hostname: &str) -> std::io::Result<Config> {
    let path = dir.join(FILE_NAME);
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<Config>(&text) {
            return Ok(cfg);
        }
    }
    std::fs::create_dir_all(dir)?;
    let cfg = Config {
        name: hostname.to_string(),
        slug: slugify(hostname),
        token: crate::auth::generate_token(),
        port: DEFAULT_PORT,
    };
    save(dir, &cfg)?;
    Ok(cfg)
}

/// Writes `<dir>/config.json` (via a temp file, so a crash can't leave it half-written).
pub fn save(dir: &Path, cfg: &Config) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let json = serde_json::to_string_pretty(cfg).map_err(std::io::Error::other)?;
    let tmp = dir.join(format!("{FILE_NAME}.tmp"));
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, dir.join(FILE_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_examples() {
        assert_eq!(slugify("Jay's ThinkPad X1"), "jays-thinkpad-x1");
        assert_eq!(slugify("MacBook-Air"), "macbook-air");
        assert_eq!(slugify("   "), "laptop");
        assert_eq!(slugify("--Weird__Name!!--"), "weird-name");
    }

    #[test]
    fn load_or_create_creates_then_reuses() {
        let dir = tempfile::tempdir().unwrap();
        let first = load_or_create(dir.path(), "ThinkPad").unwrap();
        assert_eq!(first.port, 8765);
        assert_eq!(first.name, "ThinkPad");
        assert_eq!(first.slug, "thinkpad");
        assert_eq!(first.token.len(), 64);
        assert!(dir.path().join("config.json").exists());

        let second = load_or_create(dir.path(), "SomethingElse").unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn save_then_load_keeps_new_token() {
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = load_or_create(dir.path(), "MacBook Air").unwrap();
        cfg.token = "f".repeat(64);
        save(dir.path(), &cfg).unwrap();
        assert_eq!(load_or_create(dir.path(), "x").unwrap().token, "f".repeat(64));
    }

    #[test]
    fn load_or_create_makes_missing_dir() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("a").join("b");
        assert!(load_or_create(&nested, "Mac").is_ok());
    }

    #[test]
    fn load_or_create_recovers_from_corrupt_json() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.json"), "{not json").unwrap();
        let cfg = load_or_create(dir.path(), "ThinkPad").unwrap();
        assert_eq!(cfg.token.len(), 64);
        let reread = load_or_create(dir.path(), "ThinkPad").unwrap();
        assert_eq!(cfg, reread);
    }
}
