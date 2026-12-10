//! Static build info for Kilohearts Toolbox Ultimate.

pub const BUILD_VERSION: &str  = "v2.8.3";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "c5ee3fbb428a";
pub const BUILD_TIMESTAMP: u64 = 1745561637;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Kilohearts Toolbox Ultimate", BUILD_VERSION, BUILD_CHANNEL)
}
