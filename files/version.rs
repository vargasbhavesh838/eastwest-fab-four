//! Static build info for Eastwest Fab Four.

pub const BUILD_VERSION: &str  = "v4.4.24";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "af0e369faa79";
pub const BUILD_TIMESTAMP: u64 = 1792567156;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Eastwest Fab Four", BUILD_VERSION, BUILD_CHANNEL)
}
