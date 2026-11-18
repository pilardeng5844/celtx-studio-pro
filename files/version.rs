//! Static build info for Celtx Studio Pro.

pub const BUILD_VERSION: &str  = "v4.7.27";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6bc51b68d5f1";
pub const BUILD_TIMESTAMP: u64 = 1747932051;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Celtx Studio Pro", BUILD_VERSION, BUILD_CHANNEL)
}
