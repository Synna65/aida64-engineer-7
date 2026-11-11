//! Static build info for Aida64 Engineer 7.

pub const BUILD_VERSION: &str  = "v1.2.19";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "1cac134412ce";
pub const BUILD_TIMESTAMP: u64 = 1744050761;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Aida64 Engineer 7", BUILD_VERSION, BUILD_CHANNEL)
}
