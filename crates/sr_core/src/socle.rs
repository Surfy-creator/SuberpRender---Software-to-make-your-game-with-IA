//! Brick 0 — socle: Bevy's default plugins with SuperbRender's window settings.

use bevy::{app::PluginGroupBuilder, prelude::*, window::PresentMode};

/// Window settings every SuperbRender app starts with.
/// `Socle::plugins()` returns Bevy's `DefaultPlugins` configured with them; a game can keep
/// adjusting the returned group (`.set(AssetPlugin { .. })`) before adding it.
pub struct Socle {
    pub title: String,
    /// `false` turns vsync off, for performance measurements.
    pub vsync: bool,
}

impl Default for Socle {
    fn default() -> Self {
        Self {
            title: "SuperbRender".into(),
            vsync: true,
        }
    }
}

impl Socle {
    /// The primary window described by these settings.
    pub fn window(&self) -> Window {
        let present_mode = if self.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
        Window {
            title: self.title.clone(),
            present_mode,
            ..default()
        }
    }

    /// `DefaultPlugins` with the primary window set.
    pub fn plugins(&self) -> PluginGroupBuilder {
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(self.window()),
            ..default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_follows_settings() {
        let window = Socle {
            title: "Test".into(),
            vsync: false,
        }
        .window();
        assert_eq!(window.title, "Test");
        assert_eq!(window.present_mode, PresentMode::AutoNoVsync);
        assert_eq!(
            Socle::default().window().present_mode,
            PresentMode::AutoVsync
        );
    }
}
