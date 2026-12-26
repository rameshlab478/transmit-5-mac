//! Static build info for Transmit 5 Mac.

pub const BUILD_VERSION: &str  = "v4.5.25";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "dbcd37db686f";
pub const BUILD_TIMESTAMP: u64 = 1791401829;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Transmit 5 Mac", BUILD_VERSION, BUILD_CHANNEL)
}
