//! Version string formatting for title screens and `--version`.
//!
//! Each game keeps its own `build.rs` (a build script cannot cross crates) and passes the values it
//! embeds — `env!("CARGO_PKG_VERSION")` and the git hash — to [`short_version_for`].

/// Formats `v{version} ({git_hash})`, or just `v{version}` when `git_hash` is `"unknown"`.
///
/// ```
/// use term_graphics::version::short_version_for;
/// assert_eq!(short_version_for("0.1.0", "abc1234"), "v0.1.0 (abc1234)");
/// assert_eq!(short_version_for("0.1.0", "unknown"), "v0.1.0");
/// ```
pub fn short_version_for(version: &str, git_hash: &str) -> String {
    if git_hash == "unknown" {
        format!("v{version}")
    } else {
        format!("v{version} ({git_hash})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VERSION: &str = "0.1.0";

    #[test]
    fn version_omits_unknown_git_hash() {
        assert_eq!(short_version_for(VERSION, "unknown"), format!("v{VERSION}"));
    }

    #[test]
    fn version_wraps_available_git_hash_in_parentheses() {
        assert_eq!(short_version_for(VERSION, "abc1234"), format!("v{VERSION} (abc1234)"));
    }
}
