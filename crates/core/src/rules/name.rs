use std::sync::LazyLock;

use regex::Regex;

static VERSION_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(v|build\s*)?\d+([.,]\d+){1,3}").expect("valid version token pattern")
});

static WHITESPACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+").expect("valid whitespace pattern"));

static TRAILING_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\s*\b(?<ver>v?\d+([.,]\d+){1,3})\s*$").expect("valid trailing version pattern")
});

/// Normalizes a game name for duplicate detection: version tokens removed,
/// lowercase, punctuation turned into spaces, spaces collapsed.
pub fn normalize_name(name: &str) -> String {
    if name.trim().is_empty() {
        return String::new();
    }

    let without_version = VERSION_TOKEN.replace_all(name, " ");
    let mut cleaned = String::with_capacity(without_version.len());
    for ch in without_version.to_lowercase().chars() {
        if ch.is_alphanumeric() {
            cleaned.push(ch);
        } else {
            cleaned.push(' ');
        }
    }

    WHITESPACE.replace_all(&cleaned, " ").trim().to_string()
}

/// Splits a trailing version token from a game name.
///
/// `"God of War Ragnarok v1.7"` becomes `("God of War Ragnarok", Some("1.7"))`.
/// The input is returned unchanged with `None` when no trailing version exists.
pub fn split_version(name: &str) -> (String, Option<String>) {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return (String::new(), None);
    }

    let Some(captures) = TRAILING_VERSION.captures(trimmed) else {
        return (trimmed.to_string(), None);
    };

    let whole = captures.get(0).expect("full match");
    let version = captures
        .name("ver")
        .expect("version group")
        .as_str()
        .trim_start_matches(['v', 'V'])
        .to_string();

    let cleaned = trimmed[..whole.start()].trim().trim_end_matches(['-', ' ']);
    if cleaned.is_empty() {
        return (trimmed.to_string(), None);
    }

    (cleaned.to_string(), Some(version))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_case_punctuation_and_versions() {
        assert_eq!(
            normalize_name("God of War: Ragnarok v1.7"),
            "god of war ragnarok"
        );
        assert_eq!(normalize_name("ELDEN RING 1.12.3"), "elden ring");
        assert_eq!(normalize_name("Hades II"), "hades ii");
        assert_eq!(normalize_name("  "), "");
    }

    #[test]
    fn version_tokens_do_not_break_duplicate_keys() {
        assert_eq!(
            normalize_name("Cyberpunk 2077"),
            normalize_name("Cyberpunk 2077 v2.21")
        );
    }

    #[test]
    fn splits_a_trailing_version() {
        assert_eq!(
            split_version("God of War Ragnarok v1.7"),
            ("God of War Ragnarok".to_string(), Some("1.7".to_string()))
        );
        assert_eq!(
            split_version("Stardew Valley 1.6.9"),
            ("Stardew Valley".to_string(), Some("1.6.9".to_string()))
        );
        // A bare number is part of the title, not a version: old behavior kept it too.
        assert_eq!(split_version("Portal 2"), ("Portal 2".to_string(), None));
    }

    #[test]
    fn keeps_names_without_a_version() {
        assert_eq!(split_version("Hades"), ("Hades".to_string(), None));
        assert_eq!(
            split_version("Disco Elysium - The Final Cut"),
            ("Disco Elysium - The Final Cut".to_string(), None)
        );
    }

    #[test]
    fn a_version_only_name_is_kept() {
        assert_eq!(split_version("1.5"), ("1.5".to_string(), None));
    }
}
