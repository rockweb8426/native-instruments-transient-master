//! Static build info for Native Instruments Transient Master.

pub const BUILD_VERSION: &str  = "v2.6.1";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "317497616b18";
pub const BUILD_TIMESTAMP: u64 = 1789325880;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Native Instruments Transient Master", BUILD_VERSION, BUILD_CHANNEL)
}
