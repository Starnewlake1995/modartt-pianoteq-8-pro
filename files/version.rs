//! Static build info for Modartt Pianoteq 8 Pro.

pub const BUILD_VERSION: &str  = "v1.1.0";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "18bf96ef7202";
pub const BUILD_TIMESTAMP: u64 = 1725869647;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Modartt Pianoteq 8 Pro", BUILD_VERSION, BUILD_CHANNEL)
}
