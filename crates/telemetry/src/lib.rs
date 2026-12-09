//! Privacy policy scaffolding. This crate intentionally performs no network activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TelemetryPolicy {
    pub enabled: bool,
}
impl TelemetryPolicy {
    pub fn from_env_value(value: Option<&str>) -> Self {
        Self {
            enabled: matches!(value, Some("1" | "true" | "TRUE" | "yes" | "YES")),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_by_default() {
        assert!(!TelemetryPolicy::default().enabled);
        assert!(!TelemetryPolicy::from_env_value(None).enabled);
    }
}
