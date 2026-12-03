//! SuperbRender core: the engine grows one brick at a time (docs/04_Catalogue-Briques.md).
//! Each brick is a Bevy plugin behind a cargo feature, so an unused brick is not compiled.

#[cfg(feature = "physics")]
pub mod physics;
#[cfg(feature = "shadows")]
pub mod shadows;
mod socle;

pub use socle::SocleBrick;

/// Engine version, taken from the workspace manifest.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_semver() {
        let parts: Vec<&str> = super::version().split('.').collect();
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(|p| p.parse::<u32>().is_ok()));
    }
}
