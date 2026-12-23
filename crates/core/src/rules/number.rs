/// Parses a size the way the source Excel files store it.
///
/// Invariant (dot decimal) is tried first, then Indonesian (comma decimal).
/// Thousands separators are never accepted, so "1,5" can never be read as 15.
/// Returns `None` instead of failing.
pub fn parse_gb(raw: &str) -> Option<f64> {
    let text = raw.trim();
    if text.is_empty() {
        return None;
    }

    if let Ok(value) = text.parse::<f64>()
        && value.is_finite()
    {
        return Some(value);
    }

    if text.contains(',') && !text.contains('.') {
        let swapped = text.replace(',', ".");
        if let Ok(value) = swapped.parse::<f64>()
            && value.is_finite()
        {
            return Some(value);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_dot_decimals() {
        assert_eq!(parse_gb("32.2"), Some(32.2));
        assert_eq!(parse_gb(" 7 "), Some(7.0));
        assert_eq!(parse_gb("-1.5"), Some(-1.5));
    }

    #[test]
    fn reads_comma_decimals() {
        assert_eq!(parse_gb("32,2"), Some(32.2));
        assert_eq!(parse_gb("1,5"), Some(1.5));
    }

    #[test]
    fn never_reads_a_comma_as_thousands() {
        // Under a comma-thousands locale "1,5" would become 15. It must not.
        assert_eq!(parse_gb("1,5"), Some(1.5));
        assert_eq!(parse_gb("1.234,5"), None);
        assert_eq!(parse_gb("1,234.5"), None);
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(parse_gb(""), None);
        assert_eq!(parse_gb("   "), None);
        assert_eq!(parse_gb("abc"), None);
        assert_eq!(parse_gb("NaN"), None);
        assert_eq!(parse_gb("inf"), None);
    }
}
