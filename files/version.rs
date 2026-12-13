//! Static build info for X Ways Forensics.

pub const BUILD_VERSION: &str  = "v2.8.0";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "699ef02dbd91";
pub const BUILD_TIMESTAMP: u64 = 1728693051;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "X Ways Forensics", BUILD_VERSION, BUILD_CHANNEL)
}
