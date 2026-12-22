//! Static build info for Ik Multimedia Sampletank 5.

pub const BUILD_VERSION: &str  = "v3.5.10";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "7e4b0ab09140";
pub const BUILD_TIMESTAMP: u64 = 1722867666;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ik Multimedia Sampletank 5", BUILD_VERSION, BUILD_CHANNEL)
}
