//! SuperbRender core. The Bevy adapter lands here in batch S1.

/// Engine version, taken from the workspace manifest.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_manifest() {
        assert_eq!(super::version(), "0.1.0");
    }
}
