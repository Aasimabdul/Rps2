//! Localization scaffold. Fluent resource parsing is planned for the UI phase.
pub const DEFAULT_LOCALE: &str = "en";
pub const SUPPORTED_LOCALES: &[&str] = &["en"];
pub fn is_supported(locale: &str) -> bool {
    SUPPORTED_LOCALES.contains(&locale)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn english_is_available() {
        assert!(is_supported("en"));
        assert!(!is_supported("xx"));
    }
}
