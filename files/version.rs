//! Static build info for Idera Er Studio.

pub const BUILD_VERSION: &str  = "v1.0.25";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "dcc8378f0479";
pub const BUILD_TIMESTAMP: u64 = 1764282389;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Idera Er Studio", BUILD_VERSION, BUILD_CHANNEL)
}
